use crate::{
    ast::{AstBaseNode, AstBlockNode, AstChildNode, AstNodeKind},
    core::Parser,
};

impl<'a> Parser<'a> {
    pub(crate) fn block_start(&mut self) {
        self.advance(1);
        self.root.block_start = AstBlockNode {
            defer: false,
            kind: AstNodeKind::BlockStart,
            meta: self.meta(),
            span: self.span(),
        };

        self.sync();
        self.set_mode();
    }

    pub(crate) fn text_static(&mut self) {
        self.advance(1);

        let node = AstChildNode::TextStatic(AstBaseNode {
            kind: AstNodeKind::TextStatic,
            span: self.span(),
            meta: self.meta(),
        });

        self.append_child(node);
        self.sync();
        self.set_mode();
    }

    pub(crate) fn text_expr(&mut self) {
        let node = self.repair_text_expr();
        let text_expr = AstChildNode::TextExpr(node);
        self.append_child(text_expr);
        self.sync();
        self.set_mode();
    }

    pub(crate) fn block_end(&mut self) {
        self.advance(1);
        self.root.block_end = AstBlockNode {
            defer: false,
            kind: AstNodeKind::BlockEnd,
            meta: self.meta(),
            span: self.span(),
        };
        self.sync();
        self.set_mode();
    }
}
