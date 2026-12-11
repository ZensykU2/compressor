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
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage:");
        eprintln!("  compressor entropy <file>");
        eprintln!(
            "  compressor compress [-t N] [--block-size 64M] [--profile standard|compact|max] <input> <output>"
        );
        eprintln!("  compressor decompress [-t N] <input> <output>");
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
            let input = fs::read(source).expect("cannot read input");
            let output = if compress {
                blocks::encode(&input, options)
            } else {
                blocks::decode(&input, options.threads).expect("compressed file is broken")
            };
            fs::write(destination, &output).expect("cannot write output");
        }
        other => {
            eprintln!("unknown command: {other}");
            process::exit(1);
        }
    }
}

/// Prints the message and ends the program. Never returns, hence the `!`.
fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}
