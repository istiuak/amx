use super::token::Token;

#[derive(PartialEq, Eq)]
pub(crate) enum State {
    BlockStart,
    BlockEnd,
    TextStatic,
    TextExpr,
    Complete,
}

pub struct Lexer {
    pub(crate) state: State,
    pub(crate) tokens: Vec<Token>,
    pub(crate) cursor: usize,
    pub(crate) track: usize,
    pub(crate) source: String,
    pub(crate) length: usize,
}

impl Lexer {
    pub fn new(source: String) -> Lexer {
        let length = source.len();
        Lexer {
            state: State::BlockStart,
            tokens: Vec::new(),
            cursor: 0,
            track: 0,
            source,
            length,
        }
    }

    pub fn from(&mut self, position: usize) -> Vec<Token> {
        self.cursor = position;
        self.track = position;
        self.tokens.clear();
        self.state = State::BlockStart;

        while self.inbound() && self.state != State::Complete {
            match self.state {
                State::BlockStart => self.block_start(),
                State::BlockEnd => self.block_end(),
                State::TextStatic => self.text_static(),
                State::TextExpr => self.state = State::Complete,
                State::Complete => break,
            }
        }

        std::mem::take(&mut self.tokens)
    }
}
