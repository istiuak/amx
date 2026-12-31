use crate::{char::Char, core::Lexer};

impl<'a> Lexer<'a> {
    pub(crate) fn is_block_start(&self) -> bool {
        self.peek(0) == Char::HASH && self.peek(1) == Char::COLON
    }

    pub(crate) fn is_block_end(&self) -> bool {
        self.peek(0) == Char::COLON && self.peek(1) == Char::HASH
    }

    pub(crate) fn is_opening_tag_start(&self) -> bool {
        let code = self.peek(1);

        self.peek(0) == Char::LESS_THAN
            && (code.is_ascii_alphabetic() || code == Char::UNDERSCORE || code == Char::DOLLAR)
    }

    pub(crate) fn is_declaration_start(&self) -> bool {
        let code = self.peek(2);

        self.peek(0) == Char::LESS_THAN
            && self.peek(1) == Char::EXCLAMATION_MARK
            && (code.is_ascii_alphabetic() || code == Char::UNDERSCORE || code == Char::DOLLAR)
    }

    pub(crate) fn is_closing_tag_start(&self) -> bool {
        let code = self.peek(2);

        self.peek(0) == Char::LESS_THAN
            && self.peek(1) == Char::SLASH
            && (code.is_ascii_alphabetic() || code == Char::UNDERSCORE || code == Char::DOLLAR)
    }

    pub(crate) fn is_tag_end(&self) -> bool {
        self.peek(0) == Char::GREATER_THAN
    }

    pub(crate) fn is_self_closing(&self) -> bool {
        self.peek(0) == Char::SLASH && self.peek(1) == Char::GREATER_THAN
    }

    pub(crate) fn is_tag_name(&self) -> bool {
        let code = self.peek(0);

        code.is_ascii_alphanumeric()
            || code == Char::UNDERSCORE
            || code == Char::DOLLAR
            || code == Char::MINUS
            || code == Char::DOT
    }

    pub(crate) fn is_attribute_name(&self) -> bool {
        let code = self.peek(0);

        code.is_ascii_alphanumeric()
            || code == Char::UNDERSCORE
            || code == Char::DOLLAR
            || code == Char::MINUS
            || code == Char::DOT
            || (code == Char::COLON && self.peek(1) != Char::HASH)
    }

    pub(crate) fn is_space(&self) -> bool {
        let code = self.peek(0);

        code == Char::SPACE
            || code == Char::TAB
            || code == Char::LINE_FEED
            || code == Char::VERTICAL_TAB
            || code == Char::FORM_FEED
            || code == Char::CARRIAGE_RETURN
    }

    pub(crate) fn is_equals(&self) -> bool {
        self.peek(0) == Char::EQUALS
    }

    pub(crate) fn is_quote(&self) -> bool {
        let code = self.peek(0);

        code == Char::DOUBLE_QUOTE || code == Char::SINGLE_QUOTE
    }

    pub(crate) fn is_expr_start(&self) -> bool {
        self.peek(0) == Char::OPEN_PAREN
    }

    pub(crate) fn is_expr_end(&self) -> bool {
        self.peek(0) == Char::CLOSE_PAREN
    }
}
