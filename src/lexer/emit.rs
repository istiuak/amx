use super::Lexer;
use super::core::State;
use super::token::TokenKind;

impl<'a> Lexer<'a> {
    pub(crate) fn block_start(&mut self) {
        self.advance(2);
        self.emit(TokenKind::BlockStart);
        self.state = State::TextStatic;
    }

    pub(crate) fn text_static(&mut self) {
        while self.inbound() {
            if self.is_opening_tag_start() {
                self.state = State::OpeningTag;
                break;
            }

            if self.is_closing_tag_start() {
                self.state = State::ClosingTag;
                break;
            }

            if self.is_declaration_start() {
                self.state = State::Declaration;
                break;
            }

            if self.is_expr_start() {
                self.state = State::TextExpr;
                break;
            }

            if self.is_block_end() {
                self.state = State::BlockEnd;
                break;
            }

            self.advance(1);
        }

        if self.has_content() {
            self.emit(TokenKind::TextStatic);
        }
    }

    pub(crate) fn text_expr(&mut self) {
        let start = u32::try_from(self.cursor).expect("Failed to Cast Cursor To usize");
        let outcome = self.finder.find_expr_end(start);
        let end = usize::try_from(outcome).expect("Failed to Cast Cursor To usize");
        self.cursor = end;
        self.emit(TokenKind::TextExpr);
        if self.cursor < self.length {
            self.state = State::TextStatic;
        } else {
            self.state = State::Complete;
        }
    }

    pub(crate) fn opening_tag(&mut self) {
        self.advance(1);
        self.emit(TokenKind::OpeningTagStart);
        self.state = State::Tag;
    }

    pub(crate) fn closing_tag(&mut self) {
        self.advance(2);
        self.emit(TokenKind::ClosingTagStart);
        self.state = State::Tag;
    }

    pub(crate) fn declaration(&mut self) {
        self.advance(2);
        self.emit(TokenKind::DeclarationStart);
        self.state = State::Tag;
    }

    pub(crate) fn tag(&mut self) {
        while self.inbound() && self.is_identifier() {
            self.advance(1);
        }
        self.emit(TokenKind::TagName);
        self.state = State::InTag;
    }

    pub(crate) fn in_tag(&mut self) {
        while self.inbound() && self.is_space() {
            self.advance(1);
        }

        if self.has_content() {
            self.emit(TokenKind::Space);
        }

        if self.is_identifier() {
            self.state = State::Attribute;
        } else if self.is_tag_end() {
            self.state = State::TagEnd;
        } else if self.is_self_closing() {
            self.state = State::SelfClosing;
        } else if self.is_block_end() {
            self.state = State::BlockEnd
        } else {
            self.state = State::Unknown;
        }
    }

    pub(crate) fn attribute(&mut self) {
        while self.inbound() && self.is_identifier() {
            self.advance(1);
        }

        if self.has_content() {
            self.emit(TokenKind::AttributeName);
        }

        while self.inbound() && self.is_space() {
            self.advance(1);
        }

        if self.has_content() {
            self.emit(TokenKind::Space);
        }

        if self.inbound() && self.is_equals() {
            self.advance(1);
            self.emit(TokenKind::Equals);

            while self.inbound() && self.is_space() {
                self.advance(1);
            }

            if self.has_content() {
                self.emit(TokenKind::Space);
            }

            if self.is_quote() {
                self.state = State::AttributeValueStatic;
            } else if self.is_expr_start() {
                self.state = State::AttributeValueExpr;
            } else {
                self.state = State::Unknown;
            }
        } else {
            self.state = State::InTag;
        }
    }

    pub(crate) fn attribute_value_static(&mut self) {
        let code = self.peek(0);
        self.advance(1);

        while self.inbound() {
            if self.peek(0) == code {
                self.advance(1);
                self.emit(TokenKind::AttributeValueStatic);
                self.state = State::InTag;
                return;
            }

            self.advance(1);
        }

        self.emit(TokenKind::AttributeValueStatic);
        self.state = State::Complete;
    }

    pub(crate) fn attribute_value_expr(&mut self) {
        let start = u32::try_from(self.cursor).expect("Failed to Cast Cursor To usize");
        let outcome = self.finder.find_expr_end(start);
        let end = usize::try_from(outcome).expect("Failed to Cast Cursor To usize");
        self.cursor = end;
        self.emit(TokenKind::AttributeValueExpr);
        if self.cursor < self.length {
            self.state = State::InTag;
        } else {
            self.state = State::Complete;
        }
    }

    pub(crate) fn tag_end(&mut self) {
        self.advance(1);
        self.emit(TokenKind::TagEnd);
        self.state = State::TextStatic;
    }

    pub(crate) fn self_closing(&mut self) {
        self.advance(2);
        self.emit(TokenKind::SelfClosing);
        self.state = State::TextStatic;
    }

    pub(crate) fn unknown(&mut self) {
        while self.inbound()
            && !self.is_space()
            && !self.is_block_end()
            && !self.is_tag_end()
            && !self.is_self_closing()
        {
            self.advance(1);
        }

        if self.has_content() {
            self.emit(TokenKind::Unknown);
        }

        self.state = State::InTag;
    }

    pub(crate) fn block_end(&mut self) {
        self.advance(2);
        self.emit(TokenKind::BlockEnd);
        self.state = State::Complete
    }
}
