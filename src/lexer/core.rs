use super::token::Token;
use crate::finder::Finder;
use std::mem::take;

#[derive(PartialEq, Eq)]
pub(crate) enum State {
    BlockStart,
    TextStatic,
    TextExpr,
    OpeningTag,
    ClosingTag,
    Declaration,
    Tag,
    InTag,
    Attribute,
    AttributeValueStatic,
    AttributeValueExpr,
    TagEnd,
    SelfClosing,
    Unknown,
    BlockEnd,
    Complete,
}

pub struct Lexer<'a> {
    pub(crate) state: State,
    pub(crate) tokens: Vec<Token<'a>>,
    pub(crate) cursor: usize,
    pub(crate) track: usize,
    pub(crate) source: &'a str,
    pub(crate) length: usize,
    pub(crate) finder: Finder<'a>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str, finder: Finder<'a>) -> Lexer<'a> {
        let length = source.len();
        Lexer {
            state: State::BlockStart,
            tokens: Vec::new(),
            cursor: 0,
            track: 0,
            source,
            length,
            finder,
        }
    }

    pub fn from(&'a mut self, position: usize) -> Vec<Token<'a>> {
        self.cursor = position;
        self.track = position;
        self.tokens.clear();
        self.state = State::BlockStart;

        while self.inbound() {
            match self.state {
                State::BlockStart => self.block_start(),
                State::TextStatic => self.text_static(),
                State::TextExpr => self.text_expr(),
                State::OpeningTag => self.opening_tag(),
                State::ClosingTag => self.closing_tag(),
                State::Declaration => self.declaration(),
                State::Tag => self.tag(),
                State::InTag => self.in_tag(),
                State::Attribute => self.attribute(),
                State::AttributeValueStatic => self.attribute_value_static(),
                State::AttributeValueExpr => self.attribute_value_expr(),
                State::TagEnd => self.tag_end(),
                State::SelfClosing => self.self_closing(),
                State::Unknown => self.unknown(),
                State::BlockEnd => self.block_end(),
                State::Complete => break,
            }
        }

        take(&mut self.tokens)
    }
}
