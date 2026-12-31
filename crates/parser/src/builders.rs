use lexer::TokenKind;

use crate::{
    Parser,
    core::InsertMode,
    node::{AstBaseNode, AstBlockNode, AstChildNode, AstDeclarationNode, AstNodeKind, CstNodeKind},
};

impl Parser {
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

    pub(crate) fn declaration(&mut self) {
        let mut node = AstDeclarationNode::default();

        while self.inbound() {
            let token = self.peek(0);

            if token.kind == TokenKind::DeclarationStart && !node.cst.is_empty() {
                break;
            } else if token.kind == TokenKind::DeclarationStart && node.cst.is_empty() {
                let cst_node = self.create_cst_node(CstNodeKind::DeclarationStart);
                node.cst.push(cst_node);
            } else if token.kind == TokenKind::TagName {
                node.name = token.content.to_string();
                let cst_node = self.create_cst_node(CstNodeKind::TagName);
                node.cst.push(cst_node);
            } else if token.kind == TokenKind::AttributeName {
                self.append_props(&mut node.props, &mut node.cst);
            } else if token.kind == TokenKind::Space {
                let cst_node = self.create_cst_node(CstNodeKind::Space);
                node.cst.push(cst_node);
            } else if token.kind == TokenKind::TagEnd {
                let cst_node = self.create_cst_node(CstNodeKind::TagEnd);
                node.cst.push(cst_node);
                self.sync();
                break;
            } else if token.kind == TokenKind::SelfClosing {
                let cst_node = self.create_cst_node(CstNodeKind::SelfClosing);
                node.cst.push(cst_node);
                self.sync();
                break;
            } else if token.kind == TokenKind::BlockEnd {
                break;
            } else {
                let cst_node = self.repair_unknown_token();
                node.cst.push(cst_node);
            }

            self.sync();
        }

        self.repair_tag_end(&mut node.cst);
        let declaration = AstChildNode::Declaration(node);
        self.append_child(declaration);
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
        self.mode = InsertMode::Complete;
    }
}
