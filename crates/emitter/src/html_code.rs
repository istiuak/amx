use parser::{AstChildNode, AstRootNode, CstBaseNode, CstNodeKind};

use crate::{CodeInformation, Emitter, Mapping, VirtualCode};

impl<'a> Emitter<'a> {
    pub(crate) fn emit_html_code(&self, root: &AstRootNode) -> VirtualCode {
        let start = &root.block_start.meta;
        let end = &root.block_end.meta;
        let block_end = end.offset + end.length;
        let mut expressions = vec![];

        for node in &root.nodes {
            self.collect_expressions(node, &mut expressions);
        }

        expressions.sort_by_key(|(offset, _)| std::cmp::Reverse(*offset));
        let mut code = self.original[start.offset..block_end].to_string();

        if end.length > 0 {
            code.replace_range(end.offset - start.offset.., "  ");
        }

        for (offset, length) in expressions {
            let mut filled = String::new();

            for c in self.original[offset..offset + length].chars() {
                if c == '\n' || c == '\r' {
                    filled.push(c);
                } else {
                    filled.push_str(&"#".repeat(c.len_utf16()));
                }
            }

            let from = offset - start.offset;
            code.replace_range(from..from + length, &filled);
        }

        code.replace_range(..start.length, "  ");
        let source_offset = self.original[..start.offset].encode_utf16().count();
        let length = code.encode_utf16().count();

        VirtualCode {
            code,
            mappings: vec![Mapping {
                source_offsets: vec![source_offset],
                generated_offsets: vec![0],
                lengths: vec![length],
                generated_lengths: vec![length],
                data: CodeInformation::FULL,
            }],
        }
    }

    pub(crate) fn collect_expressions(
        &self,
        node: &AstChildNode,
        expressions: &mut Vec<(usize, usize)>,
    ) {
        match node {
            AstChildNode::TextStatic(_) => {}
            AstChildNode::TextExpr(text) => expressions.push((text.meta.offset, text.meta.length)),
            AstChildNode::Declaration(declaration) => {
                self.collect_values(&declaration.cst, expressions);
            }
            AstChildNode::Tag(tag) => {
                self.collect_values(&tag.open, expressions);

                for child in &tag.children {
                    self.collect_expressions(child, expressions);
                }
            }
        }
    }

    pub(crate) fn collect_values(
        &self,
        nodes: &[CstBaseNode],
        expressions: &mut Vec<(usize, usize)>,
    ) {
        for node in nodes {
            let meta = &node.meta;

            if node.kind == CstNodeKind::AttributeValueExpr {
                expressions.push((meta.offset, meta.length));
            }
        }
    }
}
