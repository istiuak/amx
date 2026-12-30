use lexer::Token;

use crate::{
    ast::{AstBlockNode, AstFragmentNode, AstNodeKind, AstRootNode, AstTagNode},
    common::{Meta, Span},
    remidation::Remidation,
};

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
    pub(crate) root: AstRootNode,
    pub(crate) stack: Vec<AstTagNode>,
    pub(crate) remidations: Vec<Remidation>,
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
            root: AstRootNode {
                block_start: AstBlockNode {
                    kind: AstNodeKind::BlockStart,
                    defer: true,
                    meta: Meta {
                        offset: 0,
                        length: 0,
                        content: String::from(""),
                    },
                    span: Span { start: 0, end: 0 },
                },

                block_end: AstBlockNode {
                    kind: AstNodeKind::BlockEnd,
                    defer: true,
                    meta: Meta {
                        offset: 0,
                        length: 0,
                        content: String::from(""),
                    },
                    span: Span { start: 0, end: 0 },
                },
                fragment: AstFragmentNode {
                    defer: true,
                    kind: AstNodeKind::Fragment,
                    span: Span { start: 0, end: 0 },
                    meta: Meta {
                        offset: 0,
                        length: 0,
                        content: String::from(""),
                    },
                    children: vec![],
                },
            },
            stack: vec![],
            remidations: vec![],
        }
    }

    pub fn generate_tree(mut self) -> (AstRootNode, Vec<Remidation>) {
        while self.inbound() {
            match self.mode {
                InsertMode::BlockStart => self.block_start(),
                InsertMode::TextStatic => self.text_static(),
                InsertMode::TextExpr => self.text_expr(),
                InsertMode::Declaration => todo!(),
                InsertMode::OpenTag => todo!(),
                InsertMode::CloseTag => todo!(),
                InsertMode::Unknown => todo!(),
                InsertMode::BlockEnd => self.block_end(),
                InsertMode::Complete => break,
            }
        }

        (self.root, self.remidations)
    }
}
