use crate::common::{Meta, Span};

pub enum PropKind {
    FlagAttribute,
    ValueAttribute,
    FlagDirective,
    ValueDirective,
}

pub struct Prop {
    pub kind: PropKind,
    pub span: Span,
    pub meta: Meta,
    pub key: String,
    pub name: String,
    pub value: Option<String>,
}
