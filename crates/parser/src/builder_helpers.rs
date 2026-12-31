use lexer::TokenKind;

use crate::{
    Parser,
    node::{
        AstChildNode, AstDeclarationNode, CstBaseNode, CstNodeKind, Directive, Prop,
        PropKind,
    },
};

impl Parser {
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


       let mut cst_end = cst.len();
        self.append_spaces(cst);



     if self.inbound() && self.peek(0).kind == TokenKind::Equals {
            self.append_prop_value(&mut prop, cst, start);
            cst_end = cst.len();
        }

    if Directive::is_unknown(&prop) {
            // Discard repairs made inside a directive that is being removed
            self.remidations.truncate(repair_start);
            self.repair_unknown_directive(&prop);
            Parser::empty_cst_nodes(&mut cst[cst_start..cst_end]);
        } else if self.is_orphan_else(&prop) {
            self.remidations.truncate(repair_start);
            self.repair_orphan_else(&prop);
            Parser::empty_cst_nodes(&mut cst[cst_start..cst_end]);
        } else {
            props.push(prop);
        }
    }



    fn follows_condition(&self) -> bool {
        let children = self
            .stack
            .last()
            .map_or(&self.root.fragment.children, |parent| &parent.children);

        let previous = children.iter().rev().find(|child| {
            !matches!(child, AstChildNode::Text(text) if text.meta.content.trim().is_empty())
        });

        let is_condition = |prop: &Prop| {
            matches!(Directive::of(prop), Some(Directive::If | Directive::ElseIf))
        };

        let tag_has_condition = matches!(
            previous,
            Some(AstChildNode::Tag(tag)) if tag.props.iter().any(is_condition)
        );
        let declaration_has_condition = matches!(
            previous,
            Some(AstChildNode::Declaration(node)) if node.props.iter().any(is_condition)
        );

        tag_has_condition || declaration_has_condition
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
