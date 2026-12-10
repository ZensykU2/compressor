use crate::cm;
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

/// Splits `data` into `threads` blocks of about the same size and compresses
/// them at the same time. Every block learns on its own: faster, but a bit bigger.
pub fn encode(data: &[u8], threads: usize) -> Vec<u8> {
    assert!(threads >= 1, "need at least one thread");
    let block_len = data.len().div_ceil(threads).max(1);
    let blocks: Vec<&[u8]> = data.chunks(block_len).collect();
    let compressed = in_parallel(&blocks, threads, |block| cm::encode(block));

    let mut output = Vec::new();
    output.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
    for block in &compressed {
        output.extend_from_slice(&(block.len() as u64).to_le_bytes());
    }
    for block in &compressed {
        output.extend_from_slice(block);
    }
    output
}

/// Decompresses the blocks, at most `threads` at the same time.
/// Returns None if the file is broken.
pub fn decode(input: &[u8], threads: usize) -> Option<Vec<u8>> {
    assert!(threads >= 1, "need at least one thread");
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
        blocks.push(block);
        body = after;
    }
    if !body.is_empty() {
        return None; // more bytes than the table says
    }

    let mut output = Vec::new();
    for block in in_parallel(&blocks, threads, |block| cm::decode(block)) {
        output.extend(block?);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &[u8] = b"the quick brown fox jumps over the lazy dog, again and again";

    #[test]
    fn roundtrip_with_different_thread_counts() {
        for threads in 1..=3 {
            let compressed = encode(TEXT, threads);
            // How many threads decode it does not matter
            assert_eq!(decode(&compressed, 1).as_deref(), Some(TEXT));
            assert_eq!(decode(&compressed, 2).as_deref(), Some(TEXT));
        }
    }

    #[test]
    fn tiny_and_empty_inputs() {
        assert_eq!(decode(&encode(b"", 2), 1).as_deref(), Some(&b""[..]));
        // More threads than bytes: one block per byte
        assert_eq!(decode(&encode(b"ab", 3), 3).as_deref(), Some(&b"ab"[..]));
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
