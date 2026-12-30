use crate::{
    Parser,
    ast::{AstBaseNode, AstNodeKind},
    common::Meta,
    remidation::{DiagnosticCode, Remidation, RepairCode},
};

impl<'a> Parser<'a> {
    pub(crate) fn repair_text_expr(&mut self) -> AstBaseNode {
        self.advance(1);
        let span = self.span();
        let meta = self.meta();

        if meta.content.ends_with(")") {
            return AstBaseNode {
                kind: AstNodeKind::TextExpr,
                span,
                meta,
            };
        }

        let offset = meta.offset;
        let original_length = meta.length;
        let original = meta.content;

        let mut replacement = original.clone();
        replacement.push(')');
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::InsertCloseParen,
            diagnostic_code: DiagnosticCode::MissingCloseParen,
            message: String::from("Missing Closing ')'"),
            offset,
            original_length,
            original,
            replacement: replacement.clone(),
            replacement_length,
        };

        self.append_remidation(remediation);
        AstBaseNode {
            kind: AstNodeKind::TextExpr,
            span,
            meta: Meta {
                offset,
                content: replacement,
                length: replacement_length,
            },
        }
    }
}
