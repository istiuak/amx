use crate::core::Parser;
use crate::types::{Block, NodeKind};

impl<'a> Parser<'a> {
    pub(crate) fn block_start(&mut self) {
        self.advance(1);
        self.root.block_start = Block {
            defer: false,
            kind: NodeKind::BlockStart,
            meta: self.meta(),
            span: self.span(),
        };

        self.sync();
        self.set_mode();
    }

    pub(crate) fn block_end(&mut self) {
        self.advance(1);
        self.root.block_end = Block {
            defer: false,
            kind: NodeKind::BlockEnd,
            meta: self.meta(),
            span: self.span(),
        };
        self.sync();
        self.set_mode();
    }
}
