use lexer::{Token, TokenKind};

use crate::{
    Parser, Remidation,
    core::InsertMode,
    node::{AstChildNode, CstBaseNode, CstNodeKind, Directive, Meta, Prop, PropKind, Span},
};

impl Parser {
    pub(crate) fn inbound(&self) -> bool {
        self.cursor < self.length
    }

    pub(crate) fn peek(&self, offset: usize) -> &Token {
        &self.tokens[self.cursor + offset]
    }

    pub(crate) fn advance(&mut self, offset: usize) {
        self.cursor = self.cursor + offset
    }

    pub(crate) fn span(&self) -> Span {
        Span {
            start: self.track,
            end: self.cursor,
        }
    }

    pub(crate) fn meta(&self) -> Meta {
        if self.length == 0 {
            return Meta {
                offset: 0,
                length: 0,
                content: String::new(),
            };
        }

        let slice = &self.tokens[self.track..self.cursor];
        let mut length = 0;
        let mut content = String::new();

        for token in slice {
            length += token.content.len();
            content.push_str(&token.content);
        }

        Meta {
            offset: slice[0].start,
            length,
            content,
        }
    }

    pub(crate) fn sync(&mut self) {
        self.track = self.cursor;
    }

    pub(crate) fn set_mode(&mut self) {
        match self.peek(0).kind {
            TokenKind::BlockStart => self.mode = InsertMode::BlockStart,
            TokenKind::TextStatic => self.mode = InsertMode::TextStatic,
            TokenKind::TextExpr => self.mode = InsertMode::TextExpr,
            TokenKind::DeclarationStart => self.mode = InsertMode::Declaration,
            TokenKind::OpeningTagStart => self.mode = InsertMode::OpenTag,
            TokenKind::ClosingTagStart => self.mode = InsertMode::CloseTag,
            TokenKind::TagName => self.mode = InsertMode::Unknown,
            TokenKind::AttributeName => self.mode = InsertMode::Unknown,
            TokenKind::Space => self.mode = InsertMode::Unknown,
            TokenKind::Equals => self.mode = InsertMode::Unknown,
            TokenKind::AttributeValueStatic => self.mode = InsertMode::Unknown,
            TokenKind::AttributeValueExpr => self.mode = InsertMode::Unknown,
            TokenKind::TagEnd => self.mode = InsertMode::Unknown,
            TokenKind::SelfClosing => self.mode = InsertMode::Unknown,
            TokenKind::Unknown => self.mode = InsertMode::Unknown,
            TokenKind::BlockEnd => self.mode = InsertMode::BlockEnd,
        }
    }

    pub(crate) fn append_child(&mut self, node: AstChildNode) {
        match self.stack.last_mut() {
            Some(parent) => parent.children.push(node),
            None => self.root.fragment.children.push(node),
        }
    }

    pub(crate) fn append_remidation(&mut self, remidation: Remidation) {
        self.remidations.push(remidation);
    }

    pub(crate) fn append_spaces(&mut self, cst: &mut Vec<CstBaseNode>) {
        while self.inbound() {
            let token = self.peek(0);
            if token.kind != TokenKind::Space {
                break;
            }

            let cst_node = CstBaseNode {
                kind: CstNodeKind::Space,
                span: self.span(),
                meta: self.meta(),
            };
            cst.push(cst_node);
            self.sync();
        }
    }

    pub(crate) fn append_props(&mut self, props: &mut Vec<Prop>, cst: &mut Vec<CstBaseNode>) {
        let start = self.cursor;
        let mut prop = Prop::default();
        self.advance(1);

        let attribute_name_cst_node = CstBaseNode {
            kind: CstNodeKind::AttributeName,
            meta: self.meta(),
            span: self.span(),
        };

        prop.span = attribute_name_cst_node.span.clone();
        prop.meta = attribute_name_cst_node.meta.clone();
        prop.kind = PropKind::FlagAttribute;
        prop.key = attribute_name_cst_node.meta.content.clone();
        prop.name = attribute_name_cst_node.meta.content.clone();

        if attribute_name_cst_node.meta.content.starts_with('.') {
            prop.kind = PropKind::FlagDirective;
            prop.name = attribute_name_cst_node.meta.content[1..].to_string();
        }
        cst.push(attribute_name_cst_node);
        self.sync();

        self.append_spaces(cst);

        if self.inbound() && self.peek(0).kind == TokenKind::Equals {
            self.append_prop_value(&mut prop, cst, start);
        }

        if Directive::is_unknown(&prop) {
            self.repair_unknown_directive(&prop);
        } else {
            props.push(prop);
        }
    }

    pub(crate) fn append_prop_value(
        &mut self,
        prop: &mut Prop,
        cst: &mut Vec<CstBaseNode>,
        start: usize,
    ) {
        self.advance(1);

        let eq_cst_node = CstBaseNode {
            kind: CstNodeKind::Equals,
            meta: self.meta(),
            span: self.span(),
        };

        cst.push(eq_cst_node);
        self.sync();
        if prop.kind == PropKind::FlagAttribute {
            prop.kind = PropKind::ValueAttribute;
        } else if prop.kind == PropKind::FlagDirective {
            prop.kind = PropKind::ValueDirective;
        }

        self.append_spaces(cst);

        let mut value_kind = None;
        if self.inbound() {
            value_kind = Some(self.peek(0).kind.clone());
        }

        let value_node = match value_kind {
            Some(TokenKind::Unknown) => self.repair_unknown(),
            Some(TokenKind::AttributeValueStatic) => self.repair_attribute_value_static(),
            Some(TokenKind::AttributeValueExpr) => self.repair_attribute_value_expr(),
            _ => self.repair_no_attribute_value(),
        };

        prop.value = Some(value_node.meta.content.to_string());
        cst.push(value_node);

        self.track = start;
        prop.span = self.span();
        prop.meta = self.meta();
        self.sync();
    }
}
