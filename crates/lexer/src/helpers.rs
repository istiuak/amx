use crate::chars::Chars;
use crate::core::Lexer;
use crate::token::{Token, TokenKind};

impl<'a> Lexer<'a> {
    pub(crate) fn inbound(&self) -> bool {
        self.cursor < self.length
    }

    pub(crate) fn advance(&mut self, offset: usize) {
        self.cursor = self.cursor + offset;
    }

    pub(crate) fn emit(&mut self, kind: TokenKind) {
        let content = &self.source[self.track..self.cursor];
        let tok = Token::new(kind, self.track, self.cursor, content);
        self.tokens.push(tok);
        self.track = self.cursor;
    }

    pub(crate) fn peek(&self, offset: isize) -> Chars {
        let Some(idx) = self.cursor.checked_add_signed(offset) else {
            return Chars::Null;
        };

        self.source
            .as_bytes()
            .get(idx)
            .copied()
            .map(Chars::from_byte)
            .unwrap_or(Chars::Null)
    }

    pub(crate) fn has_content(&self) -> bool {
        self.track < self.cursor
    }
}
