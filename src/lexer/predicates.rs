use crate::lexer::chars::Chars;

use super::Lexer;

impl Lexer {
    pub(crate) fn is_block_start(&mut self) -> bool {
        let current = self.peek(0);
        let next = self.peek(1);
        current == Chars::Hash && next == Chars::Colon
    }

    pub(crate) fn is_block_end(&mut self) -> bool {
        let current = self.peek(0);
        let next = self.peek(1);
        current == Chars::Colon && next == Chars::Hash
    }

    pub(crate) fn is_opening_tag_start(&mut self) -> bool {
        let current = self.peek(0);
        let next = self.peek(1);
        let lower = next >= Chars::LowerA && next <= Chars::LowerZ;
        let upper = next >= Chars::UpperA && next <= Chars::UpperA;
        let name = lower || upper || next == Chars::Underscore || next == Chars::Dollar;
        current == Chars::LessThan && name
    }
}
