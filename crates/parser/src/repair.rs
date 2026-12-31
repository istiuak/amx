use lexer::TokenKind;
use crate::{
    AstBaseNode, AstNodeKind, AstTagNode, CstBaseNode, CstNodeKind, DiagnosticCode, Meta, Parser,
    Remidation, RepairCode,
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
        let mut cst_node = self.create_cst_node(CstNodeKind::Unknown);

        let remediation = Remidation {
            repair_code: RepairCode::RemoveUnknown,
            diagnostic_code: DiagnosticCode::UnExpectedToken,
            message: String::from("Unexpected token."),
            offset: cst_node.meta.offset,
            original_length: cst_node.meta.length,
            original: cst_node.meta.content,
            replacement: String::new(),
            replacement_length: 0,
        };
        self.append_remidation(remediation);

        cst_node.meta.content = String::new();
        cst_node.meta.length = 0;
        cst_node
    }

    pub(crate) fn repair_self_closing_tag_end(&mut self, cst: &mut Vec<CstBaseNode>) {
        let last = cst.last().expect("Impossible:: Cst should not be empty");

        if last.kind == CstNodeKind::TagEnd || last.kind == CstNodeKind::SelfClosing {
            return;
        }

        let span = self.span();
        let previous = &self.tokens[self.cursor - 1];
        let offset = previous.start + previous.content.len();

        let replacement = String::from("/>");
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::InsertTagEnd,
            diagnostic_code: DiagnosticCode::MissingTagEnd,
            message: String::from("Missing '>' or '/>'."),
            offset,
            original_length: 0,
            original: String::new(),
            replacement: replacement.clone(),
            replacement_length,
        };
        self.append_remidation(remediation);

        cst.push(CstBaseNode {
            kind: CstNodeKind::SelfClosing,
            span,
            meta: Meta {
                offset,
                content: replacement,
                length: replacement_length,
            },
        });
    }

    pub(crate) fn repair_tag_end(&mut self, cst: &mut Vec<CstBaseNode>) {
        let last = cst.last().expect("Impossible:: Cst should not be empty");

        if last.kind == CstNodeKind::TagEnd {
            return;
        }

        let span = self.span();
        let previous = &self.tokens[self.cursor - 1];
        let offset = previous.start + previous.content.len();

        let replacement = String::from(">");
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::InsertTagEnd,
            diagnostic_code: DiagnosticCode::MissingTagEnd,
            message: String::from("Missing '>'."),
            offset,
            original_length: 0,
            original: String::new(),
            replacement: replacement.clone(),
            replacement_length,
        };
        self.append_remidation(remediation);

        cst.push(CstBaseNode {
            kind: CstNodeKind::TagEnd,
            span,
            meta: Meta {
                offset,
                content: replacement,
                length: replacement_length,
            },
        });
    }

    pub(crate) fn repair_attribute_value_static(&mut self) -> CstBaseNode {
        let mut cst_node = self.create_cst_node(CstNodeKind::AttributeValueStatic);
        let content = &cst_node.meta.content;

        if content.len() > 1 && content.chars().next().is_some_and(|c| content.ends_with(c)) {
            return cst_node;
        }

        let offset = cst_node.meta.offset;
        let original_length = cst_node.meta.length;
        let original = cst_node.meta.content;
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

        cst_node.meta.content = replacement;
        cst_node.meta.length = replacement_length;
        cst_node
    }

    pub(crate) fn repair_attribute_value_expr(&mut self) -> CstBaseNode {
        let mut cst_node = self.create_cst_node(CstNodeKind::AttributeValueExpr);

        if cst_node.meta.content.ends_with(")") {
            return cst_node;
        }

        let offset = cst_node.meta.offset;
        let original_length = cst_node.meta.length;
        let original = cst_node.meta.content;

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

        cst_node.meta.content = replacement;
        cst_node.meta.length = replacement_length;
        cst_node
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

    pub(crate) fn repair_closing_tag_name(&mut self, name: &str) -> CstBaseNode {
        let mut cst_node = self.create_cst_node(CstNodeKind::TagName);

        if name.eq_ignore_ascii_case(&cst_node.meta.content) {
            return cst_node;
        }

        let offset = cst_node.meta.offset;
        let original_length = cst_node.meta.length;
        let original = cst_node.meta.content;

        let replacement = name.to_string();
        let replacement_length = replacement.len();

        let remediation = Remidation {
            repair_code: RepairCode::ReplaceClosingTagName,
            diagnostic_code: DiagnosticCode::MismatchedClosingTag,
            message: format!("Expected closing tag '</{name}>'."),
            offset,
            original_length,
            original,
            replacement: replacement.clone(),
            replacement_length,
        };
        self.append_remidation(remediation);

        cst_node.meta.content = replacement;
        cst_node.meta.length = replacement_length;
        cst_node
    }

    pub(crate) fn repair_stray_closing_tag(&mut self) {
        let offset = self.peek(0).start;
        let mut original = String::new();

        while self.inbound() {
            let token = self.peek(0);
            if token.kind == TokenKind::ClosingTagStart {
                let cst_node = self.create_cst_node(CstNodeKind::ClosingTagStart);
                original.push_str(&cst_node.meta.content);
            } else if token.kind == TokenKind::TagName {
                let cst_node = self.create_cst_node(CstNodeKind::TagName);
                original.push_str(&cst_node.meta.content);
            } else if token.kind == TokenKind::TagEnd {
                let cst_node = self.create_cst_node(CstNodeKind::TagEnd);
                original.push_str(&cst_node.meta.content);
                self.sync();
                break;
            } else if token.kind == TokenKind::BlockEnd {
                break;
            } else {
                let cst_node = self.create_cst_node(CstNodeKind::Unknown);
                original.push_str(&cst_node.meta.content);
            }

            self.sync();
        }

        let original_length = original.len();
        let remediation = Remidation {
            repair_code: RepairCode::RemoveStrayTag,
            diagnostic_code: DiagnosticCode::StrayClosingTag,
            message: String::from("Stray closing tag."),
            offset,
            original_length,
            original,
            replacement: String::new(),
            replacement_length: 0,
        };

        self.append_remidation(remediation);
    }

    pub(crate) fn repair_unclosed_tag(&mut self, node: &mut AstTagNode) {
        let offset = self.peek(0).start;
        let name = node.name.clone();
        let replacement = format!("</{name}>");
        let replacement_length = replacement.len();
        let remediation = Remidation {
            repair_code: RepairCode::InsertClosingTag,
            diagnostic_code: DiagnosticCode::MissingClosingTag,
            message: format!("Missing closing tag '</{name}>'."),
            offset,
            original_length: 0,
            original: String::new(),
            replacement,
            replacement_length,
        };
        self.append_remidation(remediation);
        node.close.push(CstBaseNode {
            kind: CstNodeKind::ClosingTagStart,
            span: self.span(),
            meta: Meta {
                offset,
                content: String::from("</"),
                length: 2,
            },
        });

        let name_length = name.len();
        node.close.push(CstBaseNode {
            kind: CstNodeKind::TagName,
            span: self.span(),
            meta: Meta {
                offset: offset + 2,
                content: name,
                length: name_length,
            },
        });

        node.close.push(CstBaseNode {
            kind: CstNodeKind::TagEnd,
            span: self.span(),
            meta: Meta {
                offset: offset + 2 + name_length,
                content: String::from(">"),
                length: 1,
            },
        });
    }
}
