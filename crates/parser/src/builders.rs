use crate::{
    AstBaseNode, AstBlockNode, AstChildNode, AstDeclarationNode, AstNodeKind, AstTagNode,
    CstNodeKind, InsertMode, Parser,
};
use lexer::TokenKind;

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
        let start = self.cursor;

        while self.inbound() {
            let token = self.peek(0);

            if token.kind == TokenKind::DeclarationStart {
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

        self.repair_self_closing_tag_end(&mut node.cst);
        node.span = self.span_from(start);
        node.meta = Self::computed_meta(&node.cst, &[], &[]);
        let declaration = AstChildNode::Declaration(node);
        self.append_child(declaration);
        self.sync();
        self.set_mode();
    }

    pub(crate) fn open_tag(&mut self) {
        let mut node = AstTagNode::default();
        let start = self.cursor;
        while self.inbound() {
            let token = self.peek(0);

            if token.kind == TokenKind::OpeningTagStart {
                let cst_node = self.create_cst_node(CstNodeKind::OpeningTagStart);
                node.open.push(cst_node);
            } else if token.kind == TokenKind::TagName {
                node.name = token.content.to_string();
                let cst_node = self.create_cst_node(CstNodeKind::TagName);
                node.open.push(cst_node);
            } else if token.kind == TokenKind::AttributeName {
                self.append_props(&mut node.props, &mut node.open);
            } else if token.kind == TokenKind::Space {
                let cst_node = self.create_cst_node(CstNodeKind::Space);
                node.open.push(cst_node);
            } else if token.kind == TokenKind::TagEnd {
                let cst_node = self.create_cst_node(CstNodeKind::TagEnd);
                node.open.push(cst_node);
                self.sync();
                break;
            } else if token.kind == TokenKind::SelfClosing {
                let cst_node = self.create_cst_node(CstNodeKind::SelfClosing);
                node.open.push(cst_node);
                self.sync();
                break;
            } else if token.kind == TokenKind::BlockEnd {
                break;
            } else {
                let cst_node = self.repair_unknown_token();
                node.open.push(cst_node);
            }

            self.sync();
        }

        self.repair_self_closing_tag_end(&mut node.open);
        node.span = self.span_from(start);
        node.meta = Self::computed_meta(&node.open, &node.children, &node.close);
        if self.is_component(&node.name) {
            node.component = true;
        }

        if node
            .open
            .last()
            .is_some_and(|n| n.kind == CstNodeKind::SelfClosing)
        {
            node.self_closing = true;
            let tag = AstChildNode::Tag(node);
            self.append_child(tag);
        } else {
            self.stack.push(node);
        }

        self.set_mode();
    }

    pub(crate) fn close_tag(&mut self) {
        let Some(mut node) = self.stack.pop() else {
            self.repair_stray_closing_tag();
            self.set_mode();
            return;
        };

        while self.inbound() {
            let token = self.peek(0);
            if token.kind == TokenKind::ClosingTagStart {
                let cst_node = self.create_cst_node(CstNodeKind::ClosingTagStart);
                node.close.push(cst_node);
            } else if token.kind == TokenKind::TagName {
                let cst_node = self.repair_closing_tag_name(&node.name);
                node.close.push(cst_node);
            } else if token.kind == TokenKind::TagEnd {
                let cst_node = self.create_cst_node(CstNodeKind::TagEnd);
                node.close.push(cst_node);
                self.sync();
                break;
            } else if token.kind == TokenKind::BlockEnd {
                break;
            } else {
                let cst_node = self.repair_unknown_token();
                node.open.push(cst_node);
            }

            self.sync();
        }

        self.repair_tag_end(&mut node.close);
        node.span = self.span_from(node.span.start);
        node.meta = Self::computed_meta(&node.open, &node.children, &node.close);
        let tag = AstChildNode::Tag(node);
        self.append_child(tag);
        self.set_mode();
    }

    pub(crate) fn block_end(&mut self) {
        while !self.stack.is_empty() {
            let mut node = self.stack.pop().unwrap();
            self.repair_unclosed_tag(&mut node);
            node.span = self.span_from(node.span.start);
            node.meta = Self::computed_meta(&node.open, &node.children, &node.close);
            let tag = AstChildNode::Tag(node);
            self.append_child(tag);
        }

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
