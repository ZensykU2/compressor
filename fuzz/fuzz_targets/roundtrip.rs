#![no_main]

use compressor::{Options, Profile, process};
use libfuzzer_sys::fuzz_target;
use std::io::{self, Cursor};

fuzz_target!(|data: &[u8]| {
    // Bound the cost of a single case to at most three small blocks.
    if data.len() > 4096 {
        return;
    }
    let selector = data.first().copied().unwrap_or(0);
    let profile = match selector % 3 {
        0 => Profile::Compact,
        1 => Profile::Standard,
        _ => Profile::Max,
    };
    let blocks = 1 + usize::from((selector / 3) % 3);
    let options = Options {
        profile,
        block_size: data.len().div_ceil(blocks).max(1),
        ..Options::default()
    };
    let mut archive = Vec::new();
    process(&mut Cursor::new(data), &mut archive, true, options).unwrap();
    let mut decoded = Vec::new();
    process(
        &mut Cursor::new(&archive),
        &mut decoded,
        false,
        Options::default(),
    )
    .unwrap();
    assert_eq!(decoded, data);

    // A proper prefix of a valid archive always lacks a header or payload byte.
    let offset = u16::from_le_bytes(data.last_chunk().copied().unwrap_or_default());
    let cut = usize::from(offset) % archive.len();
    let error = process(
        &mut Cursor::new(&archive[..cut]),
        &mut io::sink(),
        false,
        Options::default(),
    )
    .unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
});
