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
mod predictor;

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  compressor entropy <file>");
        eprintln!("  compressor compress <input> <output>");
        eprintln!("  compressor decompress <input> <output>");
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
            let (threads, files) = read_threads(&args[2..]);
            if files.len() < 2 {
                fail("missing output file");
            }
            let input = fs::read(&files[0]).expect("cannot read input");
            let output = if args[1] == "compress" {
                blocks::encode(&input, threads)
            } else {
                blocks::decode(&input, threads).expect("compressed file is broken")
            };
            fs::write(&files[1], &output).expect("cannot write output");
        }
        other => {
            eprintln!("unknown command: {other}");
            process::exit(1);
        }
    }
}

/// Reads an optional "-t N" in front of the file names. Without it: 1 thread.
fn read_threads(args: &[String]) -> (usize, &[String]) {
    match args {
        [flag, number, rest @ ..] if flag == "-t" => match number.parse() {
            Ok(threads) if threads >= 1 => (threads, rest),
            _ => fail("-t needs a number of at least 1"),
        },
        _ => (1, args),
    }
}

/// Prints the message and ends the program. Never returns, hence the `!`.
fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}
