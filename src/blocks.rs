use crate::checksum::checksum;
use crate::cm;
use crate::options::{Options, Profile};

const MAGIC: &[u8; 4] = b"MLCM";
const VERSION: u8 = 1;
use std::thread;

/// The file starts with the number of blocks as a u32.
const COUNT_SIZE: usize = size_of::<u32>();

/// Then comes the compressed size of every block as a u64, then the blocks.
const SIZE_SIZE: usize = size_of::<u64>();

/// Runs `work` on every item, at most `threads` at the same time.
/// The results come back in the same order as the items.
fn in_parallel<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let work = &work;
    let mut results = Vec::with_capacity(items.len());
    for batch in items.chunks(threads) {
        thread::scope(|scope| {
            let workers: Vec<_> = batch
                .iter()
                .map(|item| scope.spawn(move || work(item)))
                .collect();
            for worker in workers {
                results.push(worker.join().expect("a worker thread failed"));
            }
        });
    }
    results
}

/// Block boundaries are independent of scheduling.
pub fn encode(data: &[u8], options: Options) -> Vec<u8> {
    let blocks: Vec<&[u8]> = data.chunks(options.block_size).collect();
    let threads = options.threads;
    let compressed = in_parallel(&blocks, threads, |block| cm::encode(block, options.profile));

    let mut output = Vec::new();
    output.extend_from_slice(MAGIC);
    output.extend_from_slice(&[VERSION, options.profile as u8]);
    output.extend_from_slice(&(data.len() as u64).to_le_bytes());
    for (block, original) in compressed.iter().zip(blocks) {
        output.extend_from_slice(&(block.len() as u64).to_le_bytes());
        output.extend_from_slice(&checksum(block, original).to_le_bytes());
        output.extend_from_slice(block);
    }
    output
}

pub fn decode(input: &[u8], threads: usize) -> Option<Vec<u8>> {
    let Some(header) = input.strip_prefix(MAGIC) else {
        return decode_legacy(input, threads);
    };
    let (id, header) = header.strip_prefix(&[VERSION])?.split_first()?;
    let profile = Profile::from_id(*id)?;
    let (length, mut rest) = header.split_first_chunk::<8>()?;
    let mut remaining = u64::from_le_bytes(*length);
    let mut blocks = Vec::new();
    while remaining > 0 {
        let (size, body) = rest.split_first_chunk::<8>()?;
        let (crc, body) = body.split_first_chunk::<4>()?;
        let size = usize::try_from(u64::from_le_bytes(*size)).ok()?;
        let (block, after) = body.split_at_checked(size)?;
        let (len, _) = block.split_first_chunk::<8>()?;
        let len = u64::from_le_bytes(*len) & !cm::RAW;
        if len == 0 || len > u32::MAX as u64 {
            return None;
        }
        remaining = remaining.checked_sub(len)?;
        blocks.push((block, u32::from_le_bytes(*crc)));
        rest = after;
    }
    if !rest.is_empty() {
        return None;
    }
    let mut output = Vec::new();
    for result in in_parallel(&blocks, threads, |&(block, expected)| {
        let bytes = cm::decode(block, profile)?;
        (checksum(block, &bytes) == expected).then_some(bytes)
    }) {
        output.extend(result?);
    }
    Some(output)
}

// Unversioned two-mixer archives from 7c77d81 have a size directory.
fn decode_legacy(input: &[u8], threads: usize) -> Option<Vec<u8>> {
    let (count, rest) = input.split_first_chunk::<COUNT_SIZE>()?;
    let count = u32::from_le_bytes(*count) as usize;

    // The table of sizes must fit into the file, before we trust it
    let table_len = count.checked_mul(SIZE_SIZE)?;
    if rest.len() < table_len {
        return None;
    }
    let (table, mut body) = rest.split_at(table_len);
    let (sizes, _) = table.as_chunks::<SIZE_SIZE>();

    let mut blocks = Vec::with_capacity(count);
    for size in sizes {
        let size = usize::try_from(u64::from_le_bytes(*size)).ok()?;
        if body.len() < size {
            return None;
        }
        let (block, after) = body.split_at(size);
        let (length, _) = block.split_first_chunk::<8>()?;
        if u64::from_le_bytes(*length) > u32::MAX as u64 {
            return None;
        }
        blocks.push(block);
        body = after;
    }
    if !body.is_empty() {
        return None; // more bytes than the table says
    }

    let mut output = Vec::new();
    for block in in_parallel(&blocks, threads, |block| {
        cm::decode(block, Profile::Standard)
    }) {
        output.extend(block?);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(data: &[u8], threads: usize) -> Vec<u8> {
        super::encode(
            data,
            Options {
                threads,
                block_size: 17,
                ..Options::default()
            },
        )
    }

    const TEXT: &[u8] = b"the quick brown fox jumps over the lazy dog, again and again";

    #[test]
    fn roundtrip_with_different_thread_counts() {
        for threads in 1..=3 {
            let compressed = encode(TEXT, threads);
            assert_eq!(compressed, encode(TEXT, 1));
            assert_eq!(decode(&compressed, 1).as_deref(), Some(TEXT));
            assert_eq!(decode(&compressed, 2).as_deref(), Some(TEXT));
        }
    }

    #[test]
    fn tiny_and_empty_inputs() {
        assert_eq!(decode(&encode(b"", 2), 1).as_deref(), Some(&b""[..]));
        assert_eq!(decode(&encode(b"ab", 3), 3).as_deref(), Some(&b"ab"[..]));
    }

    #[test]
    fn legacy_two_block_archive() {
        let mut archive = vec![2, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0];
        let block = [
            60, 0, 0, 0, 0, 0, 0, 0, 150, 148, 86, 121, 194, 81, 97, 111, 38, 148, 28, 231, 23,
            136, 177, 107, 208, 75,
        ];
        archive.extend(block.repeat(2));
        assert_eq!(decode(&archive, 1).unwrap(), b"abcabcabcXYZ".repeat(10));
    }

    #[test]
    fn rejects_unknown_formats_and_damaged_blocks() {
        let archive = encode(TEXT, 1);
        for offset in [0, 4, 5, 6, 14, 22, 26, 34, archive.len() - 1] {
            let mut bad = archive.clone();
            bad[offset] ^= 1;
            assert!(decode(&bad, 1).is_none(), "byte {offset}");
        }
    }

    #[test]
    fn broken_files_are_rejected() {
        let compressed = encode(TEXT, 2);
        assert_eq!(decode(&compressed[..compressed.len() - 1], 1), None); // cut off
        let mut longer = compressed.clone();
        longer.push(0);
        assert_eq!(decode(&longer, 1), None); // extra byte at the end
        assert_eq!(decode(&[0xFF; 4], 1), None); // claims 4 billion blocks
        assert_eq!(decode(&[1, 0], 1), None); // too short for the count
    }
}
