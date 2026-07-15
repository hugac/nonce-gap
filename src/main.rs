use std::env;
use std::path::PathBuf;
use std::process;

use nonce_tracker::{find_gaps, load_file};

fn usage() -> &'static str {
    "usage: nonces <txs.jsonl> --address <0x...>

Reads JSONL transactions with address and nonce fields."
}

struct Options {
    path: PathBuf,
    address: String,
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut path = None;
    let mut address = None;
    let mut args = args;
    while let Some(arg) = args.next() {
        if arg == "--address" {
            address = Some(args.next().ok_or("missing value for --address")?);
        } else if let Some(value) = arg.strip_prefix("--address=") {
            address = Some(value.to_string());
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag: {arg}"));
        } else if path.is_some() {
            return Err("multiple input files".to_string());
        } else {
            path = Some(PathBuf::from(arg));
        }
    }
    let path = path.ok_or("missing input file")?;
    let address = address.ok_or("missing --address")?;
    if !address.starts_with("0x") {
        return Err("address must start with 0x".to_string());
    }
    Ok(Options { path, address })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{}", usage());
        return;
    }
    let options = match parse_args(args.into_iter()) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("nonces: {message}");
            eprintln!("{}", usage());
            process::exit(2);
        }
    };
    let nonces = match load_file(&options.path, &options.address) {
        Ok(nonces) => nonces,
        Err(err) => {
            eprintln!("nonces: {err}");
            process::exit(1);
        }
    };
    if nonces.is_empty() {
        println!("address {} has no transactions", options.address);
        return;
    }
    let gaps = find_gaps(&nonces);
    println!("address {}", options.address);
    println!("transactions {}", nonces.len());
    println!("nonce range {}..{}", nonces[0], nonces[nonces.len() - 1]);
    println!("gaps {}", gaps.len());
    for gap in gaps {
        println!(
            "missing {}..{} after {} ({} slots)",
            gap.start, gap.end, gap.after, gap.count
        );
    }
}