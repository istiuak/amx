use crate::types::{Block, Fragment, Meta, NodeKind, Root, Span};
use lexer::Token;

pub(crate) enum InsertMode {
    BlockStart,
    TextStatic,
    TextExpr,
    Declaration,
    OpenTag,
    CloseTag,
    Unknown,
    BlockEnd,
    Complete,
}

pub struct Parser<'a> {
    pub(crate) tokens: Vec<Token<'a>>,
    pub(crate) length: usize,
    pub(crate) track: usize,
    pub(crate) cursor: usize,
    pub(crate) mode: InsertMode,
    pub(crate) root: Root,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<Token<'a>>) -> Self {
        let length = tokens.len();
        Self {
            tokens,
            length,
            track: 0,
            cursor: 0,
            mode: InsertMode::BlockStart,
            root: Root {
                block_start: Block {
                    kind: NodeKind::BlockStart,
                    defer: true,
                    meta: Meta {
                        offset: 0,
                        length: 0,
                        content: String::from(""),
                    },
                    span: Span { start: 0, end: 0 },
                },

                block_end: Block {
                    kind: NodeKind::BlockEnd,
                    defer: true,
                    meta: Meta {
                        offset: 0,
                        length: 0,
                        content: String::from(""),
                    },
                    span: Span { start: 0, end: 0 },
                },
                fragment: Fragment {},
            },
        }
    }

    pub fn generate_tree(&mut self) {
        while self.inbound() {
            match self.mode {
                InsertMode::BlockStart => self.block_start(),
                InsertMode::TextStatic => todo!(),
                InsertMode::TextExpr => todo!(),
                InsertMode::Declaration => todo!(),
                InsertMode::OpenTag => todo!(),
                InsertMode::CloseTag => todo!(),
                InsertMode::Unknown => todo!(),
                InsertMode::BlockEnd => todo!(),
                InsertMode::Complete => break,
            }
        }
    }
}
