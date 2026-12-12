#![no_main]

use compressor::{Options, process};
use libfuzzer_sys::fuzz_target;
use std::io::{self, Cursor};

fuzz_target!(|data: &[u8]| {
    let options = Options {
        memory: Some(64 * 1024 * 1024),
        ..Options::default()
    };
    // Both success and a normal decode error are valid for arbitrary input.
    let _ = process(&mut Cursor::new(data), &mut io::sink(), false, options);
});
