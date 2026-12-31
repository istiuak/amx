use crate::{AstRootNode, Remidation};
use std::{fs, io, path::Path};

pub fn log_tree(root: &AstRootNode) {
    let json = serde_json::to_string_pretty(root).unwrap();
    println!("{json}");
}

pub fn write_tree(root: &AstRootNode, path: impl AsRef<Path>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(root).unwrap();
    fs::write(path, json)
}

pub fn log_remidations(remidations: &[Remidation]) {
    let json = serde_json::to_string_pretty(remidations).unwrap();
    println!("{json}");
}

pub fn write_remidations(remidations: &[Remidation], path: impl AsRef<Path>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(remidations).unwrap();
    fs::write(path, json)
}
