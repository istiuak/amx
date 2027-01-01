use lexer::Token;

use crate::{
    Remidation,
    node::{AstBlockNode, AstNodeKind, AstRootNode, AstTagNode},
};

pub enum InsertMode {
    BlockStart,
    TextStatic,
    TextExpr,
    Declaration,
    OpenTag,
    CloseTag,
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
                block_start: AstBlockNode::default(AstNodeKind::BlockStart),
                block_end: AstBlockNode::default(AstNodeKind::BlockEnd),
                nodes: vec![],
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
                InsertMode::OpenTag => self.open_tag(),
                InsertMode::CloseTag => self.close_tag(),
                InsertMode::BlockEnd => self.block_end(),
                InsertMode::Complete => break,
            }
        }

        if self.root.block_end.defer {
            self.repair_block_end();
        }

        (self.root, self.remidations)
    }
}
