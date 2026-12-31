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

pub struct Parser {
    pub(crate) tokens: Vec<Token>,
    pub(crate) length: usize,
    pub(crate) track: usize,
    pub(crate) cursor: usize,
    pub(crate) mode: InsertMode,
    pub(crate) root: AstRootNode,
    pub(crate) stack: Vec<AstTagNode>,
    pub(crate) remidations: Vec<Remidation>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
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
                    meta: Meta::default(),
                    span: Span::default(),
                },

                block_end: AstBlockNode {
                    kind: AstNodeKind::BlockEnd,
                    defer: true,
                    meta: Meta::default(),
                    span: Span::default(),
                },
                fragment: AstFragmentNode {
                    defer: true,
                    kind: AstNodeKind::Fragment,
                    span: Span::default(),
                    meta: Meta::default(),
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
                InsertMode::Declaration => self.declaration(),
                InsertMode::OpenTag => todo!(),
                InsertMode::CloseTag => todo!(),
                InsertMode::Unknown => panic!("Parser State Currepted"),
                InsertMode::BlockEnd => self.block_end(),
                InsertMode::Complete => break,
            }
        }

        (self.root, self.remidations)
    }
}
