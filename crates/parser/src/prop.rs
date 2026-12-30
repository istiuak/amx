use crate::common::{Meta, Span};

#[derive(Debug)]
pub enum PropKind {
    FlagAttribute,
    ValueAttribute,
    FlagDirective,
    ValueDirective,
}


#[derive(Debug)]
pub struct Prop {
    pub kind: PropKind,
    pub span: Span,
    pub meta: Meta,
    pub key: String,
    pub name: String,
    pub value: Option<String>,
}
