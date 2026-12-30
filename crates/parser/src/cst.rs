use crate::common::{Meta, Span};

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

pub struct CstBaseNode {
    pub kind: CstNodeKind,
    pub span: Span,
    pub meta: Meta,
}
