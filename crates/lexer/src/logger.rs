use crate::Token;
use std::{fs, io, path::Path};

pub fn log_tokens(tokens: &[Token]) {
    let json = serde_json::to_string_pretty(tokens).unwrap();
    println!("{json}");
}

pub fn write_tokens(tokens: &[Token], path: impl AsRef<Path>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(tokens).unwrap();
    fs::write(path, json)
}
