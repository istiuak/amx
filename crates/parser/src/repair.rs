use crate::{
    DiagnosticCode, Parser, Remidation, RepairCode,
    node::{AstBaseNode, AstNodeKind, CstBaseNode, CstNodeKind, Meta},
};

impl Parser {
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

    pub(crate) fn repair_unknown_token(&mut self) -> CstBaseNode {
        self.advance(1);
        let span = self.span();
        let meta = self.meta();

        let replacement = String::from("");
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::RemoveUnknown,
            diagnostic_code: DiagnosticCode::UnExpectedToken,
            message: String::from("Unexpected token."),
            offset: meta.offset,
            original_length: meta.length,
            original: meta.content,
            replacement: replacement.clone(),
            replacement_length,
        };
        self.append_remidation(remediation);

        CstBaseNode {
            kind: CstNodeKind::Unknown,
            span,
            meta: Meta {
                offset: meta.offset,
                content: replacement,
                length: replacement_length,
            },
        }
    }

    pub(crate) fn repair_tag_end(&mut self, cst: &mut Vec<CstBaseNode>) {
        let last = cst.last().expect("cst should not be empty");

        if last.kind == CstNodeKind::TagEnd || last.kind == CstNodeKind::SelfClosing {
            return;
        }

        let span = self.span();
        let previous = &self.tokens[self.cursor - 1];
        let offset = previous.start + previous.content.len();

        let remediation = Remidation {
            repair_code: RepairCode::InsertTagEnd,
            diagnostic_code: DiagnosticCode::MissingTagEnd,
            message: String::from("Missing '>'."),
            offset,
            original_length: 0,
            original: String::new(),
            replacement: String::from(">"),
            replacement_length: 1,
        };

        cst.push(CstBaseNode {
            kind: CstNodeKind::TagEnd,
            span,
            meta: Meta {
                offset,
                content: remediation.replacement,
                length: remediation.replacement_length,
            },
        })
    }

    pub(crate) fn repair_attribute_value_static(&mut self) -> CstBaseNode {
        self.advance(1);
        let span = self.span();
        let meta = self.meta();

        if meta.content.len() > 1
            && meta
                .content
                .chars()
                .next()
                .is_some_and(|c| meta.content.ends_with(c))
        {
            return CstBaseNode {
                kind: CstNodeKind::AttributeValueStatic,
                span,
                meta,
            };
        }

        let offset = meta.offset;
        let original_length = meta.length;
        let original = meta.content;
        let first = original.chars().next().unwrap_or_default();

        let mut replacement = original.clone();
        replacement.push(first);
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::InsertCloseQuote,
            diagnostic_code: DiagnosticCode::MissingCloseQuote,
            message: format!("Missing Closing {first}"),
            offset,
            original_length,
            original,
            replacement: replacement.clone(),
            replacement_length,
        };

        self.append_remidation(remediation);

        CstBaseNode {
            kind: CstNodeKind::AttributeValueStatic,
            span,
            meta: Meta {
                offset,
                content: replacement,
                length: replacement_length,
            },
        }
    }

    pub(crate) fn repair_attribute_value_expr(&mut self) -> CstBaseNode {
        self.advance(1);
        let span = self.span();
        let meta = self.meta();

        if meta.content.ends_with(")") {
            return CstBaseNode {
                kind: CstNodeKind::AttributeValueExpr,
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
            message: "Missing Closing ')'".to_string(),
            offset,
            original_length,
            original,
            replacement: replacement.clone(),
            replacement_length,
        };

        self.append_remidation(remediation);
        CstBaseNode {
            kind: CstNodeKind::AttributeValueExpr,
            span,
            meta: Meta {
                offset,
                content: replacement,
                length: replacement_length,
            },
        }
    }

    pub(crate) fn repair_no_attribute_value(&mut self) -> CstBaseNode {
        let span = self.span();
        let previous = &self.tokens[self.cursor - 1];
        let offset = previous.start + previous.content.len();

        let replacement = "\"\"".to_string();
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::InsertEmptyValue,
            diagnostic_code: DiagnosticCode::MissingAttributeValue,
            message: "Missing attribute value.".to_string(),
            offset,
            original_length: 0,
            original: String::new(),
            replacement: replacement.clone(),
            replacement_length,
        };

        self.append_remidation(remediation);

        CstBaseNode {
            kind: CstNodeKind::AttributeValueStatic,
            span,
            meta: Meta {
                offset,
                content: replacement,
                length: replacement_length,
            },
        }
    }
}
