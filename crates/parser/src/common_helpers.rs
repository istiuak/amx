use lexer::{Token, TokenKind};

use crate::{
    Parser, Remidation,
    core::InsertMode,
    node::{AstChildNode, Meta, Span},
};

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
        match self.peek(0).kind {
            TokenKind::BlockStart => self.mode = InsertMode::BlockStart,
            TokenKind::TextStatic => self.mode = InsertMode::TextStatic,
            TokenKind::TextExpr => self.mode = InsertMode::TextExpr,
            TokenKind::DeclarationStart => self.mode = InsertMode::Declaration,
            TokenKind::OpeningTagStart => self.mode = InsertMode::OpenTag,
            TokenKind::ClosingTagStart => self.mode = InsertMode::CloseTag,
            TokenKind::TagName => self.mode = InsertMode::Unknown,
            TokenKind::AttributeName => self.mode = InsertMode::Unknown,
            TokenKind::Space => self.mode = InsertMode::Unknown,
            TokenKind::Equals => self.mode = InsertMode::Unknown,
            TokenKind::AttributeValueStatic => self.mode = InsertMode::Unknown,
            TokenKind::AttributeValueExpr => self.mode = InsertMode::Unknown,
            TokenKind::TagEnd => self.mode = InsertMode::Unknown,
            TokenKind::SelfClosing => self.mode = InsertMode::Unknown,
            TokenKind::Unknown => self.mode = InsertMode::Unknown,
            TokenKind::BlockEnd => self.mode = InsertMode::BlockEnd,
        }
    }

    pub(crate) fn append_child(&mut self, node: AstChildNode) {
        match self.stack.last_mut() {
            Some(parent) => parent.children.push(node),
            None => self.root.fragment.children.push(node),
        }
    }

    pub(crate) fn append_remidation(&mut self, remidation: Remidation) {
        self.remidations.push(remidation);
    }




    
}
