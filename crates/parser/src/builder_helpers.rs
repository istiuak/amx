use lexer::TokenKind;

use crate::{
    Parser,
    node::{CstBaseNode, CstNodeKind, Prop, PropKind},
};

impl Parser {
    pub(crate) fn append_props(&mut self, props: &mut Vec<Prop>, cst: &mut Vec<CstBaseNode>) {
        let mut prop = Prop::default();
        self.advance(1);
        let attribute_name_cst_node = CstBaseNode {
            kind: CstNodeKind::AttributeName,
            meta: self.meta(),
            span: self.span(),
        };

        prop.kind = PropKind::FlagAttribute;
        prop.span = attribute_name_cst_node.span.clone();
        prop.meta = attribute_name_cst_node.meta.clone();
        prop.key = attribute_name_cst_node.meta.content.clone();
        prop.name = attribute_name_cst_node.meta.content.clone();
        prop.value = None;
        if attribute_name_cst_node.meta.content.starts_with('.') {
            prop.kind = PropKind::FlagDirective;
            prop.name = attribute_name_cst_node.meta.content[1..].to_string();
        }

        cst.push(attribute_name_cst_node);
        self.sync();

        if self.peek(0).kind == TokenKind::Space {
            let cst_node = self.create_cst_node(CstNodeKind::Space);
            cst.push(cst_node);
        }

        if self.inbound() && self.peek(0).kind == TokenKind::Equals {
            self.append_prop_value(&mut prop, cst);
        }

        props.push(prop);
    }

    pub(crate) fn append_prop_value(&mut self, prop: &mut Prop, cst: &mut Vec<CstBaseNode>) {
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

        if self.peek(0).kind == TokenKind::Space {
            let cst_node = self.create_cst_node(CstNodeKind::Space);
            cst.push(cst_node);
        }

        let value_token = self.peek(0);
        if value_token.kind == TokenKind::AttributeValueStatic {
            let cst_node = self.repair_attribute_value_static();
            prop.value = Some(cst_node.meta.content.to_string());
            cst.push(cst_node);
        } else if value_token.kind == TokenKind::AttributeValueExpr {
            let cst_node = self.repair_attribute_value_expr();
            prop.value = Some(cst_node.meta.content.to_string());
            cst.push(cst_node);
        } else if value_token.kind == TokenKind::Unknown {
            let cst_node = self.repair_unknown_token();
            prop.value = Some(cst_node.meta.content.to_string());
            cst.push(cst_node);
        } else {
            let cst_node = self.repair_no_attribute_value();
            prop.value = Some(cst_node.meta.content.to_string());
            cst.push(cst_node);
        }

        self.track = prop.span.start;
        prop.span = self.span();
        prop.meta = self.meta();
        self.sync();
    }
}
