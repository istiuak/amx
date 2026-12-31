use std::{fs, io, path::Path};
use crate::AstRootNode;

pub fn log_tree(root: &AstRootNode) {
    let json = serde_json::to_string_pretty(root).unwrap();
    println!("{json}");
}

pub fn write_tree(root: &AstRootNode, path: impl AsRef<Path>) -> io::Result<()> {
    let json = serde_json::to_string_pretty(root).unwrap();
    fs::write(path, json)
}
