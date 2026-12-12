mod apm;
mod arithmetic;
mod blocks;
mod checksum;
mod cm;
mod counter;
mod entropy;
mod hash_table;
mod history_map;
mod match_model;
mod mixer;
mod model;
mod options;
mod predictor;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  compressor entropy <file>");
        eprintln!(
            "  compressor compress [-t N] [--memory SIZE] [--block-size SIZE] [--profile standard|compact|max] <input> <output>"
        );
        eprintln!("  compressor decompress [-t N] [--memory SIZE] <input> <output>");
        eprintln!(
            "  Options may come before or after paths. Use -- before paths starting with '-'."
        );
        eprintln!("  Default blocks are 64M (8M for compact). Sizes use binary K, M or G.");
        eprintln!(
            "  Memory starts at 512M and scales with available workers unless --memory is set."
        );
        process::exit(1);
    }

    match args[1].as_str() {
        "entropy" => {
            let data = fs::read(&args[2]).expect("cannot read file");
            let h = entropy::order0_entropy(&data);
            let min_bytes = h * data.len() as f64 / 8.0;
            println!("Size:        {} bytes", data.len());
            println!("Entropy:     {:.4} bits per byte", h);
            println!("Order-0 min: {:.0} bytes", min_bytes);
        }
        "compress" | "decompress" => {
            let compress = args[1] == "compress";
            let (options, source, destination) =
                options::Options::parse(&args[2..], compress).unwrap_or_else(|msg| fail(msg));
            if let Err(error) = process_file(source, Path::new(destination), compress, options) {
                fail(&error.to_string());
            }
        }
        other => {
            eprintln!("unknown command: {other}");
            process::exit(1);
        }
    }
}

/// Publish only a complete archive or a fully verified decode. Keep the
/// temporary file beside the destination so the final rename stays local.
fn process_file(
    source: &str,
    destination: &Path,
    compress: bool,
    options: options::Options,
) -> io::Result<()> {
    let mut input = fs::File::open(source)?;
    let temporary = destination.with_file_name(format!(".mlcm-{}.tmp", process::id()));
    let mut output = fs::File::create_new(&temporary)?;
    let result =
        blocks::process(&mut input, &mut output, compress, options).and_then(|()| output.flush());
    drop(output);
    drop(input);
    let result = result.and_then(|()| fs::rename(&temporary, destination));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Prints the message and ends the program. Never returns, hence the `!`.
fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_decode_preserves_the_previous_destination() {
        let dir = std::env::temp_dir().join(format!("mlcm-test-{}", process::id()));
        fs::create_dir(&dir).unwrap();
        let source = dir.join("bad.cmp");
        let destination = dir.join("existing");
        fs::write(&source, b"MLCM").unwrap();
        fs::write(&destination, b"keep me").unwrap();
        let result = process_file(
            source.to_str().unwrap(),
            &destination,
            false,
            options::Options::default(),
        );
        assert!(result.is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"keep me");
        fs::remove_file(source).unwrap();
        fs::remove_file(destination).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
