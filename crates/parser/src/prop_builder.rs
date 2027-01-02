use crate::{CstBaseNode, CstNodeKind, Parser, Prop, PropKind};
use lexer::TokenKind;
impl Parser {
    pub(crate) const DIRECTIVES: &[&str] = &[".if", ".elseif", ".else", ".for"];

    pub(crate) const EVENTS: &[&str] = &[
        "onclick",
        "oninput",
        "onchange",
        "onsubmit",
        "onkeydown",
        "onload",
        "onerror",
    ];

    pub(crate) fn set_prop_kind(prop: &mut Prop, node_kind: CstNodeKind) {
        let is_directive = prop.key.starts_with('.');

        if node_kind == CstNodeKind::AttributeValueStatic {
            prop.kind = if is_directive {
                PropKind::StaticValueDirective
            } else {
                PropKind::StaticValueAttribute
            };
        } else if node_kind == CstNodeKind::AttributeValueExpr {
            prop.kind = if is_directive {
                PropKind::ExprValueDirective
            } else {
                PropKind::ExprValueAttribute
            };
        } else if node_kind == CstNodeKind::AttributeName {
            prop.kind = if is_directive {
                PropKind::FlagDirective
            } else {
                PropKind::FlagAttribute
            };
        }
    }

    pub(crate) fn append_props(&mut self, props: &mut Vec<Prop>, cst: &mut Vec<CstBaseNode>) {
        let cst_start = cst.len();
        let mut prop = Prop::default();
        self.advance(1);
        let attribute_name_cst_node = CstBaseNode {
            kind: CstNodeKind::AttributeName,
            meta: self.meta(),
            span: self.span(),
        };

        prop.span = attribute_name_cst_node.span.clone();
        prop.meta = attribute_name_cst_node.meta.clone();
        prop.key = attribute_name_cst_node.meta.content.clone();
        prop.value = None;
        Self::set_prop_kind(&mut prop, CstNodeKind::AttributeName);
        cst.push(attribute_name_cst_node);
        self.sync();

        if self.peek(0).kind == TokenKind::Space {
            let cst_node = self.create_cst_node(CstNodeKind::Space);
            cst.push(cst_node);
            self.sync();
        }

        if self.inbound() && self.peek(0).kind == TokenKind::Equals {
            self.append_prop_value(&mut prop, cst);
        }

        let valid_prop = self.validate_prop(&prop, props, &mut cst[cst_start..]);
        if valid_prop {
            props.push(prop);
        }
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

        if self.peek(0).kind == TokenKind::Space {
            let cst_node = self.create_cst_node(CstNodeKind::Space);
            cst.push(cst_node);
            self.sync();
        }

        if self.inbound() && self.peek(0).kind == TokenKind::AttributeValueStatic {
            let cst_node = self.repair_attribute_value_static();
            prop.value = Some(cst_node.meta.content.to_string());
            Self::set_prop_kind(prop, CstNodeKind::AttributeValueStatic);
            cst.push(cst_node);
        } else if self.inbound() && self.peek(0).kind == TokenKind::AttributeValueExpr {
            let cst_node = self.repair_attribute_value_expr();
            prop.value = Some(cst_node.meta.content.to_string());
            Self::set_prop_kind(prop, CstNodeKind::AttributeValueExpr);
            cst.push(cst_node);
        } else if self.inbound() && self.peek(0).kind == TokenKind::Unknown {
            let cst_node = self.repair_unknown_attribute_value();
            prop.value = Some(cst_node.meta.content.to_string());
            Self::set_prop_kind(prop, CstNodeKind::AttributeValueStatic);
            cst.push(cst_node);
        } else {
            let cst_node = self.repair_no_attribute_value();
            prop.value = Some(cst_node.meta.content.to_string());
            Self::set_prop_kind(prop, CstNodeKind::AttributeValueStatic);
            cst.push(cst_node);
        }

        self.track = prop.span.start;
        prop.span = self.span();
        prop.meta = self.meta();
        self.sync();
    }

    pub(crate) fn validate_prop(
        &mut self,
        prop: &Prop,
        props: &[Prop],
        nodes: &mut [CstBaseNode],
    ) -> bool {
        let lower_case_key = prop.key.to_ascii_lowercase();
        let mut valid_prop = true;

        if prop.key.starts_with('.') && !Self::DIRECTIVES.contains(&lower_case_key.as_str()) {
            self.empty_cst_nodes_content(nodes);
            self.repair_unknown_directive(prop);
            valid_prop = false;
        }

        if Self::EVENTS.contains(&lower_case_key.as_str()) {
            self.empty_cst_nodes_content(nodes);
            self.repair_event_handler(prop);
            valid_prop = false;
        }

        if lower_case_key == ".else" && prop.kind != PropKind::FlagDirective {
            self.empty_cst_nodes_content(nodes);
            self.repair_invalid_directive(prop, "'.else' cannot have a value.");
            valid_prop = false;
        }

        if [".for", ".elseif", ".if"].contains(&lower_case_key.as_str())
            && prop.kind != PropKind::ExprValueDirective
        {
            self.empty_cst_nodes_content(nodes);
            self.repair_invalid_directive(prop, "Directive needs an expression value: (...).");
            valid_prop = false;
        }

        if Self::DIRECTIVES.contains(&lower_case_key.as_str())
            && props.iter().any(|existing| {
                Self::DIRECTIVES.contains(&existing.key.to_ascii_lowercase().as_str())
            })
        {
            self.empty_cst_nodes_content(nodes);
            self.repair_invalid_directive(prop, "Only one directive is allowed per element.");
            valid_prop = false;
        }

        if lower_case_key == ".else" || lower_case_key == ".elseif" {
            let follows_if = self.previous_element().is_some_and(|tag| {
                tag.props.iter().any(|previous| {
                    previous.key.to_ascii_lowercase() == ".if"
                        || previous.key.to_ascii_lowercase() == ".elseif"
                })
            });

            if !follows_if {
                self.empty_cst_nodes_content(nodes);
                self.repair_invalid_directive(
                    prop,
                    "Needs a previous element with '.if' or '.elseif'.",
                );
                valid_prop = false;
            }
        }

        valid_prop
    }
}
