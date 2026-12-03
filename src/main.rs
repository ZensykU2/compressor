mod apm;
mod arithmetic;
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
            if args.len() < 4 {
                eprintln!("missing output file");
                process::exit(1);
            }
            let input = fs::read(&args[2]).expect("cannot read input");
            let output = if args[1] == "compress" {
                cm::encode(&input)
            } else {
                cm::decode(&input).expect("compressed file is broken")
            };
            fs::write(&args[3], &output).expect("cannot write output");
        }
        other => {
            eprintln!("unknown command: {other}");
            process::exit(1);
        }
    }
}
