use parser::AstRootNode;

use crate::{EmitOutput, Mapping, VirtualCode};

pub struct Emitter<'a> {
    pub(crate) original: &'a str,
    pub(crate) generated: String,
    pub(crate) mappings: Vec<Mapping>,
    pub(crate) generated_offset: usize,
    pub(crate) generated_length: usize,
    pub(crate) name_count: usize,
    pub(crate) target: String,
}

impl<'a> Emitter<'a> {
    pub fn new(original: &'a str, generated_offset: usize) -> Self {
        Self {
            original,
            generated: String::new(),
            mappings: vec![],
            generated_offset,
            generated_length: 0,
            name_count: 0,
            target: String::from("__$ht__out"),
        }
    }

    pub fn emit(mut self, root: &AstRootNode) -> EmitOutput {
        let html = self.emit_html_code(root);
        self.emit_ts_code(root);

        EmitOutput {
            ts: VirtualCode {
                code: self.generated,
                mappings: self.mappings,
            },
            html,
        }
    }
}
