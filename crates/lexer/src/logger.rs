use crate::Token;
use std::{fs, path::Path};

pub fn log_tokens(tokens: &[Token]) {
    let json = serde_json::to_string_pretty(tokens).unwrap();
    println!("{json}");
}

pub fn write_tokens(tokens: &[Token], path: impl AsRef<Path>) {
    let json = serde_json::to_string_pretty(tokens).unwrap();
    fs::write(path, json).expect("Failed To Write Tokens");
}
