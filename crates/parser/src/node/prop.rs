use serde::Serialize;

use crate::{Meta, Span};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum PropKind {
    FlagAttribute,
    StaticValueAttribute,
    ExprValueAttribute,
    FlagDirective,
    StaticValueDirective,
    ExprValueDirective,
}

#[derive(Debug, Serialize)]
pub struct Prop {
    pub kind: PropKind,
    pub span: Span,
    pub meta: Meta,
    pub key: String,
    pub value: Option<String>,
}

impl Prop {
    pub(crate) fn default() -> Self {
        Self {
            kind: PropKind::FlagAttribute,
            span: Span::default(),
            meta: Meta::default(),
            key: String::from(""),
            value: None,
        }
    }
}
