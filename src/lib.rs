use std::{env, fs};

/// Usage: cargo run --bin 01 -- [1|2] [ex|<path>]
pub fn read_input(day: u8) -> (Option<u8>, String) {
    let args: Vec<String> = env::args().skip(1).collect();
    let part = args.iter().find_map(|a| a.parse::<u8>().ok());
    let path = match args.iter().find(|a| a.parse::<u8>().is_err()).map(String::as_str) {
        Some("ex") => format!("examples/{day:02}.txt"),
        Some(p) => p.to_string(),
        None => format!("inputs/{day:02}.txt"),
    };
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    (part, raw)
}

pub fn standard_parser(path: &str) -> String {
    std::fs::read_to_string(path).unwrap().trim().to_string()
}

pub mod djikstra;
pub mod transformer;