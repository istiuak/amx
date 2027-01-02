use std::{fs, path::Path};

use crate::EmitOutput;

pub fn log_emit_output(output: &EmitOutput) {
    let json = serde_json::to_string_pretty(output).unwrap();
    println!("{json}");
}

pub fn write_emit_output(output: &EmitOutput, path: impl AsRef<Path>) {
    let json = serde_json::to_string_pretty(output).unwrap();
    fs::write(path, json).expect("Failed TO Write Emit Content ")
}
