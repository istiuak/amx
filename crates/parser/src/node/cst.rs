use crate::node::{Meta, Span};

#[derive(Debug,PartialEq, Eq)]
pub enum CstNodeKind {
    DeclarationStart,
    TagName,
    AttributeName,
    Space,
    Equals,
    AttributeValueStatic,
    AttributeValueExpr,
    Unknown,
    TagEnd,
    SelfClosing,
}

#[derive(Debug)]
pub struct CstBaseNode {
    pub kind: CstNodeKind,
    pub span: Span,
    pub meta: Meta,
}
