use crate::chars::Chars;
use crate::core::Lexer;

impl<'a> Lexer<'a> {
    pub(crate) fn is_block_start(&self) -> bool {
        self.peek(0) == Chars::Hash && self.peek(1) == Chars::Colon
    }

    pub(crate) fn is_block_end(&self) -> bool {
        self.peek(0) == Chars::Colon && self.peek(1) == Chars::Hash
    }

    pub(crate) fn is_opening_tag_start(&self) -> bool {
        self.peek(0) == Chars::LessThan && Self::is_name_start(self.peek(1))
    }

    pub(crate) fn is_declaration_start(&self) -> bool {
        self.peek(0) == Chars::LessThan
            && self.peek(1) == Chars::ExclamationMark
            && Self::is_name_start(self.peek(2))
    }

    pub(crate) fn is_closing_tag_start(&self) -> bool {
        self.peek(0) == Chars::LessThan
            && self.peek(1) == Chars::Slash
            && Self::is_name_start(self.peek(2))
    }

    pub(crate) fn is_tag_end(&self) -> bool {
        self.peek(0) == Chars::GreaterThan
    }

    pub(crate) fn is_self_closing(&self) -> bool {
        self.peek(0) == Chars::Slash && self.peek(1) == Chars::GreaterThan
    }

    pub(crate) fn is_identifier(&self) -> bool {
        let code = self.peek(0);

        Self::is_name_start(code)
            || code == Chars::Minus
            || code == Chars::Dot
            || (code >= Chars::Digit0 && code <= Chars::Digit9)
    }

    pub(crate) fn is_space(&self) -> bool {
        let code = self.peek(0);

        code == Chars::Space
            || code == Chars::Tab
            || code == Chars::VerticalTab
            || code == Chars::LineFeed
            || code == Chars::FormFeed
            || code == Chars::CarriageReturn
    }

    pub(crate) fn is_equals(&self) -> bool {
        self.peek(0) == Chars::Equals
    }

    pub(crate) fn is_quote(&self) -> bool {
        let code = self.peek(0);
        code == Chars::DoubleQuote || code == Chars::SingleQuote
    }

    pub(crate) fn is_expr_start(&self) -> bool {
        self.peek(0) == Chars::OpenParen
    }

    pub(crate) fn is_expr_end(&self) -> bool {
        self.peek(0) == Chars::CloseParen
    }

    pub(crate) fn is_name_start(code: Chars) -> bool {
        (code >= Chars::LowerA && code <= Chars::LowerZ)
            || (code >= Chars::UpperA && code <= Chars::UpperZ)
            || code == Chars::Underscore
            || code == Chars::Dollar
    }
}
