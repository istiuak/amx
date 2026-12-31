use lexer::TokenKind;

use crate::{
    Parser,
    node::{
        AstBaseNode, AstBlockNode, AstChildNode, AstDeclarationNode, AstNodeKind,
        BuiltInDeclarations, CstBaseNode, CstNodeKind, is_valid_declaration,
    },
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
        let start = self.cursor;
        let mut node = AstDeclarationNode::default();

        while self.inbound() {
            let token = self.peek(0);
            match token.kind {
                TokenKind::DeclarationStart => {
                    if !node.cst.is_empty() {
                        break;
                    }

                    self.advance(1);
                    let cst_node = CstBaseNode {
                        kind: CstNodeKind::DeclarationStart,
                        meta: self.meta(),
                        span: self.span(),
                    };
                    node.cst.push(cst_node);
                }
                TokenKind::TagName => {
                    node.name = token.content.to_string();
                    self.advance(1);
                    let cst_node = CstBaseNode {
                        kind: CstNodeKind::TagName,
                        meta: self.meta(),
                        span: self.span(),
                    };
                    node.cst.push(cst_node);
                }
                TokenKind::Space => {
                    self.append_spaces(&mut node.cst);
                }
                TokenKind::AttributeName => {
                    self.append_props(&mut node.props, &mut node.cst);
                }
                TokenKind::TagEnd => {
                    self.advance(1);
                    let cst_node = CstBaseNode {
                        kind: CstNodeKind::TagEnd,
                        meta: self.meta(),
                        span: self.span(),
                    };
                    node.cst.push(cst_node);
                    self.sync();
                    break;
                }
                TokenKind::SelfClosing => {
                    self.advance(1);
                    let cst_node = CstBaseNode {
                        kind: CstNodeKind::SelfClosing,
                        meta: self.meta(),
                        span: self.span(),
                    };
                    node.cst.push(cst_node);
                    self.sync();
                    break;
                }
                TokenKind::OpeningTagStart => break,
                TokenKind::ClosingTagStart => break,
                TokenKind::BlockEnd => break,
                _ => {
                    let cst_node = self.repair_unknown();
                    node.cst.push(cst_node);
                }
            }

            self.sync();
        }

        self.repair_tag_end(&mut node.cst);
        if is_valid_declaration(&node.name) {
            let declaration = AstChildNode::Declaration(node);
            self.append_child(declaration);
        } else {
            self.track = start;
            let meta = self.meta();
            self.repair_unknown_declaration(meta);
        }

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
