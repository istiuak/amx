use crate::{AstChildNode, CstBaseNode, CstNodeKind, InsertMode, Meta, Parser, Remidation, Span};
use lexer::{Token, TokenKind};

impl Parser {
    pub(crate) fn inbound(&self) -> bool {
        self.cursor < self.length
    }

    pub(crate) fn peek(&self, offset: usize) -> &Token {
        &self.tokens[self.cursor + offset]
    }

    pub(crate) fn advance(&mut self, offset: usize) {
        self.cursor = self.cursor + offset
    }

    pub(crate) fn span(&self) -> Span {
        Span {
            start: self.track,
            end: self.cursor,
        }
    }

    pub(crate) fn span_from(&self, start: usize) -> Span {
        Span {
            start,
            end: self.cursor,
        }
    }



    pub(crate) fn meta(&self) -> Meta {
        if self.length == 0 {
            return Meta {
                offset: 0,
                length: 0,
                content: String::new(),
            };
        }

        let slice = &self.tokens[self.track..self.cursor];
        let mut length = 0;
        let mut content = String::new();

        for token in slice {
            length += token.content.len();
            content.push_str(&token.content);
        }

        Meta {
            offset: slice[0].start,
            length,
            content,
        }
    }

    pub(crate) fn sync(&mut self) {
        self.track = self.cursor;
    }

    pub(crate) fn set_mode(&mut self) {
        let token = self.peek(0);
        if token.kind == TokenKind::BlockStart {
            self.mode = InsertMode::BlockStart
        } else if token.kind == TokenKind::TextStatic {
            self.mode = InsertMode::TextStatic
        } else if token.kind == TokenKind::TextExpr {
            self.mode = InsertMode::TextExpr
        } else if token.kind == TokenKind::DeclarationStart {
            self.mode = InsertMode::Declaration
        } else if token.kind == TokenKind::OpeningTagStart {
            self.mode = InsertMode::OpenTag
        } else if token.kind == TokenKind::ClosingTagStart {
            self.mode = InsertMode::CloseTag
        } else if token.kind == TokenKind::BlockEnd {
            self.mode = InsertMode::BlockEnd
        }
    }

    pub(crate) fn create_cst_node(&mut self, kind: CstNodeKind) -> CstBaseNode {
        self.advance(1);
        CstBaseNode {
            kind: kind,
            meta: self.meta(),
            span: self.span(),
        }
    }

    pub(crate) fn is_component(&self, name: &str) -> bool {
        let first = name
            .chars()
            .next()
            .expect("Impossible:: TagName Is Empty. Its Not a Valid Token");

        first.is_ascii_uppercase() || first == '_' || first == '$' || name.contains('.')
    }

    pub(crate) fn append_child(&mut self, node: AstChildNode) {
        match self.stack.last_mut() {
            Some(parent) => parent.children.push(node),
            None => self.root.nodes.push(node),
        }
    }

    pub(crate) fn append_remidation(&mut self, remidation: Remidation) {
        self.remidations.push(remidation);
    }

    pub(crate) fn computed_meta(
        open: &[CstBaseNode],
        children: &[AstChildNode],
        close: &[CstBaseNode],
    ) -> Meta {
        let mut content = String::new();
        for node in open {
            content.push_str(&node.meta.content);
        }

        for child in children {
            content.push_str(child.content());
        }

        for node in close {
            content.push_str(&node.meta.content);
        }

        Meta {
            offset: open[0].meta.offset,
            length: content.len(),
            content,
        }
    }
}
