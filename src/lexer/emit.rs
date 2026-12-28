use super::Lexer;
use super::core::State;
use super::token::TokenKind;

impl Lexer {
    pub(crate) fn block_start(&mut self) {
        self.advance(2);
        self.emit(TokenKind::BlockStart);
        self.state = State::Complete
    }

    pub(crate) fn text_static(&mut self) {
        while self.inbound() {
            if self.is_block_end() {
                self.state = State::BlockEnd;
                break;
            }
        }
    }

    pub(crate) fn block_end(&mut self) {
        self.advance(2);
        self.emit(TokenKind::BlockEnd);
        self.state = State::Complete
    }
}
