use crate::checksum::checksum;
use crate::cm;
use crate::options::{MIB, Options, Profile};
use std::collections::VecDeque;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

const MAGIC: &[u8; 4] = b"MLCM";
const VERSION: u8 = 1;

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid or damaged archive")
}

fn read_array<const N: usize>(reader: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    reader.read_exact(&mut bytes)?;
    Ok(bytes)
}

enum Layout {
    Source { remaining: u64 },
    Archive { remaining: u64 },
    Legacy { directory: u64, end: u64 },
}

#[derive(Clone, Copy)]
enum Operation {
    Encode,
    Decode { prefix: [u8; 8], crc: Option<u32> },
}

struct Block {
    original: usize,
    input_size: usize,
    operation: Operation,
}

impl Layout {
    fn open(
        input: &mut (impl Read + Seek),
        output: &mut impl Write,
        compress: bool,
        options: &mut Options,
    ) -> io::Result<Self> {
        let size = input.seek(SeekFrom::End(0))?;
        input.rewind()?;
        if compress {
            output.write_all(MAGIC)?;
            output.write_all(&[VERSION, options.profile as u8])?;
            output.write_all(&size.to_le_bytes())?;
            return Ok(Self::Source { remaining: size });
        }
        let magic = read_array(input)?;
        if &magic == MAGIC {
            let [version, id] = read_array(input)?;
            if version != VERSION {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unsupported MLCM version",
                ));
            }
            options.profile = Profile::from_id(id).ok_or_else(invalid)?;
            let remaining = u64::from_le_bytes(read_array(input)?);
            Ok(Self::Archive { remaining })
        } else {
            // 7c77d81: a u32 count followed by a directory of u64 sizes.
            // Seek to each entry so even a large directory uses constant RAM.
            options.profile = Profile::Standard;
            let end = 4 + u64::from(u32::from_le_bytes(magic)) * 8;
            if end > size {
                return Err(invalid());
            }
            input.seek(SeekFrom::Start(end))?;
            Ok(Self::Legacy { directory: 4, end })
        }
    }

    fn next(
        &mut self,
        input: &mut (impl Read + Seek),
        block_size: usize,
    ) -> io::Result<Option<Block>> {
        let (packed, crc) = match self {
            Self::Source { remaining } => {
                let len = (*remaining).min(block_size as u64);
                *remaining -= len;
                return Ok((len != 0).then_some(Block {
                    original: len as usize,
                    input_size: len as usize,
                    operation: Operation::Encode,
                }));
            }
            Self::Archive { remaining } => {
                if *remaining == 0 {
                    return Ok(None);
                }
                (
                    u64::from_le_bytes(read_array(input)?),
                    Some(u32::from_le_bytes(read_array(input)?)),
                )
            }
            Self::Legacy { directory, end } => {
                if directory == end {
                    return Ok(None);
                }
                let position = input.stream_position()?;
                input.seek(SeekFrom::Start(*directory))?;
                let size = u64::from_le_bytes(read_array(input)?);
                *directory += 8;
                input.seek(SeekFrom::Start(position))?;
                (size, None)
            }
        };
        let prefix = read_array(input)?;
        let length = u64::from_le_bytes(prefix);
        let raw = length & cm::RAW != 0;
        let original = length & !cm::RAW;
        if original == 0
            || original > u32::MAX as u64
            || packed < 8
            || (raw && (crc.is_none() || packed != original + 8))
            || (!raw && (packed < 12 || packed > 32 * original + 12))
        {
            return Err(invalid());
        }
        if let Self::Archive { remaining } = self {
            *remaining = remaining.checked_sub(original).ok_or_else(invalid)?;
        }
        Ok(Some(Block {
            original: original as usize,
            input_size: usize::try_from(packed).map_err(|_| invalid())?,
            operation: Operation::Decode { prefix, crc },
        }))
    }
}

impl Block {
    fn memory(&self, profile: Profile) -> io::Result<usize> {
        let mut tables = 6 * (64usize << profile.line_bits()) + (4usize << profile.match_bits());
        if self.original <= 32 * 1024 {
            // At most two group lookups per byte plus the first line. Include
            // geometric growth, one reallocating table, group maps and match keys.
            let groups = (2 * self.original + 1)
                .next_power_of_two()
                .min(1 << (profile.line_bits() - 2));
            tables = 7 * groups * 256 + (6usize << profile.line_bits()) + 2 * MIB;
        }
        if let Operation::Decode { prefix, .. } = self.operation
            && u64::from_le_bytes(prefix) & cm::RAW != 0
        {
            tables = 0;
        }
        // APM, direct contexts, mixer, worker stack and allocation headroom.
        (tables + 10 * MIB + cm::SLACK)
            .checked_add(self.original)
            .and_then(|n| n.checked_add(self.input_size))
            .ok_or_else(invalid)
    }

    fn read(&self, input: &mut impl Read, mut buffers: Buffers) -> io::Result<Buffers> {
        let output_size = match self.operation {
            Operation::Encode => self.original + cm::SLACK,
            Operation::Decode { .. } => self.original,
        };
        // Release both obsolete allocations before reserving either new one.
        // Compressed input and decoded output sizes can change in opposite directions.
        if buffers.input.capacity() != self.input_size {
            buffers.input = Vec::new();
        }
        if buffers.output.capacity() != output_size {
            buffers.output = Vec::new();
        }
        prepare(&mut buffers.input, self.input_size)?;
        prepare(&mut buffers.output, output_size)?;
        if let Operation::Decode { prefix, .. } = self.operation {
            buffers.input.extend_from_slice(&prefix);
        }
        let offset = buffers.input.len();
        buffers.input.resize(self.input_size, 0);
        input.read_exact(&mut buffers.input[offset..])?;
        Ok(buffers)
    }
}

// Never carry a large allocation into a smaller block's reservation.
fn prepare(bytes: &mut Vec<u8>, size: usize) -> io::Result<()> {
    bytes.clear();
    bytes.try_reserve_exact(size).map_err(io::Error::other)
}

#[derive(Default)]
struct Buffers {
    input: Vec<u8>,
    output: Vec<u8>,
}

struct ResultBlock {
    buffers: Buffers,
    crc: Option<u32>,
}

impl ResultBlock {
    fn write(self, output: &mut impl Write) -> io::Result<Buffers> {
        let data = &self.buffers.output;
        if let Some(crc) = self.crc {
            output.write_all(&(data.len() as u64).to_le_bytes())?;
            output.write_all(&crc.to_le_bytes())?;
        }
        output.write_all(data)?;
        Ok(self.buffers)
    }
}

fn transform(
    operation: Operation,
    mut buffers: Buffers,
    profile: Profile,
) -> io::Result<ResultBlock> {
    let crc = match operation {
        Operation::Encode => {
            buffers.output = cm::encode(&buffers.input, profile, buffers.output);
            Some(checksum(&buffers.output, &buffers.input))
        }
        Operation::Decode { crc, .. } => {
            buffers.output =
                cm::decode(&buffers.input, profile, buffers.output).ok_or_else(invalid)?;
            if crc.is_some_and(|expected| checksum(&buffers.input, &buffers.output) != expected) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "block checksum mismatch",
                ));
            }
            None
        }
    };
    Ok(ResultBlock { buffers, crc })
}

struct Worker {
    jobs: Sender<(Operation, Buffers)>,
    results: Receiver<io::Result<ResultBlock>>,
}

fn worker_failed<T>(_: T) -> io::Error {
    io::Error::other("worker failed")
}

impl Worker {
    // One job per worker in flight. Dropping the sender ends the scoped loop,
    // including when the reader or writer exits early.
    fn start<'scope>(
        scope: &'scope thread::Scope<'scope, '_>,
        profile: Profile,
    ) -> io::Result<Self> {
        let (jobs, incoming) = mpsc::channel();
        let (completed, results) = mpsc::channel();
        thread::Builder::new().spawn_scoped(scope, move || {
            for (operation, buffers) in incoming {
                if completed
                    .send(transform(operation, buffers, profile))
                    .is_err()
                {
                    break;
                }
            }
        })?;
        Ok(Self { jobs, results })
    }
}

/// Only admit a block after reserving space for its predictor and both buffers.
/// Keep completed blocks in input order and release them immediately on write.
pub fn process(
    input: &mut (impl Read + Seek),
    output: &mut impl Write,
    compress: bool,
    mut options: Options,
) -> io::Result<()> {
    let mut layout = Layout::open(input, output, compress, &mut options)?;
    let workers = options
        .threads
        .min(thread::available_parallelism().map_or(1, usize::from));
    thread::scope(|scope| -> io::Result<()> {
        let mut pending = VecDeque::new();
        let mut idle = Vec::new();
        let mut recycled = Buffers::default();
        let mut available = options.memory;
        let mut next = layout.next(input, options.block_size)?;
        while next.is_some() || !pending.is_empty() {
            while pending.len() < workers
                && let Some(block) = &next
            {
                let cost = block.memory(options.profile)?;
                if cost > options.memory {
                    return Err(io::Error::other(format!(
                        "block needs at least {} MiB; increase --memory or encode smaller blocks",
                        cost.div_ceil(MIB)
                    )));
                }
                if cost > available {
                    break;
                }
                available -= cost;
                let buffers = block.read(input, std::mem::take(&mut recycled))?;
                let worker = match idle.pop() {
                    Some(worker) => worker,
                    None => Worker::start(scope, options.profile)?,
                };
                worker
                    .jobs
                    .send((block.operation, buffers))
                    .map_err(worker_failed)?;
                pending.push_back((cost, worker));
                next = layout.next(input, options.block_size)?;
            }
            if let Some((cost, worker)) = pending.pop_front() {
                recycled = worker
                    .results
                    .recv()
                    .map_err(worker_failed)??
                    .write(output)?;
                idle.push(worker);
                available += cost;
            }
        }
        if input.read(&mut [0])? != 0 {
            return Err(invalid());
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(data: &[u8], threads: usize) -> Vec<u8> {
        let mut output = Vec::new();
        process(
            &mut std::io::Cursor::new(data),
            &mut output,
            true,
            Options {
                threads,
                block_size: 17,
                ..Options::default()
            },
        )
        .unwrap();
        output
    }

    fn decode(data: &[u8], threads: usize) -> Option<Vec<u8>> {
        let mut output = Vec::new();
        process(
            &mut std::io::Cursor::new(data),
            &mut output,
            false,
            Options {
                threads,
                ..Options::default()
            },
        )
        .ok()?;
        Some(output)
    }

    #[test]
    fn compact_stream_fits_a_small_budget() {
        let options = Options {
            profile: Profile::Compact,
            memory: 64 * MIB,
            block_size: 8 * MIB,
            ..Options::default()
        };
        let block = Block {
            input_size: options.block_size,
            original: options.block_size,
            operation: Operation::Encode,
        };
        assert!(block.memory(options.profile).unwrap() <= options.memory);
    }

    #[test]
    fn budgets_and_lengths_are_checked_before_allocating() {
        let mut input = std::io::Cursor::new(TEXT);
        let options = Options {
            memory: 1,
            ..Options::default()
        };
        assert!(process(&mut input, &mut Vec::new(), true, options).is_err());
        let mut archive = encode(TEXT, 1);
        archive[6..14].copy_from_slice(&u64::MAX.to_le_bytes());
        archive[26..34].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(decode(&archive, 1).is_none());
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
    fn all_profiles_roundtrip_reused_buffers_and_reject_a_bad_last_block() {
        let mut bytes = b"hello world".repeat(400);
        bytes.extend((0..4096).map(|i| (i * 137) as u8));
        bytes.extend_from_slice(b"end");
        for profile in [Profile::Standard, Profile::Compact, Profile::Max] {
            let mut archive = Vec::new();
            let options = Options {
                profile,
                threads: 3,
                block_size: 2048,
                memory: 40 * MIB,
            };
            process(
                &mut std::io::Cursor::new(&bytes),
                &mut archive,
                true,
                options,
            )
            .unwrap();
            assert_eq!(archive[5], profile as u8);
            assert_eq!(decode(&archive, 2).unwrap(), bytes);
            *archive.last_mut().unwrap() ^= 1;
            assert!(decode(&archive, 2).is_none());
        }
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
