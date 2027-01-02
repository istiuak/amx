use serde::Serialize;
use crate::CodeInformation;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mapping {
    pub source_offsets: Vec<usize>,
    pub generated_offsets: Vec<usize>,
    pub lengths: Vec<usize>,
    pub generated_lengths: Vec<usize>,
    pub data: CodeInformation,
}

#[derive(Debug, Serialize)]
pub struct VirtualCode {
    pub code: String,
    pub mappings: Vec<Mapping>,
}

#[derive(Debug, Serialize)]
pub struct EmitOutput {
    pub ts: VirtualCode,
    pub html: VirtualCode,
}
