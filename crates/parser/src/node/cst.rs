use serde::Serialize;

use crate::{Meta, Span};

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum CstNodeKind {
    DeclarationStart,
    OpeningTagStart,
    ClosingTagStart,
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

#[derive(Debug, Serialize)]
pub struct CstBaseNode {
    pub kind: CstNodeKind,
    pub span: Span,
    pub meta: Meta,
}
