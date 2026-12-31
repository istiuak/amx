use crate::{CstBaseNode, Meta, Prop, Span};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub enum AstNodeKind {
    Root,
    BlockStart,
    BlockEnd,
    TextStatic,
    TextExpr,
    Declaration,
    Tag,
}

#[derive(Debug, Serialize)]
pub struct AstBaseNode {
    pub kind: AstNodeKind,
    pub span: Span,
    pub meta: Meta,
}

#[derive(Debug, Serialize)]
pub struct AstDeclarationNode {
    pub kind: AstNodeKind,
    pub name: String,
    pub meta: Meta,
    pub span: Span,
    pub props: Vec<Prop>,
    pub cst: Vec<CstBaseNode>,
}

impl AstDeclarationNode {
    pub(crate) fn default() -> Self {
        Self {
            kind: AstNodeKind::Declaration,
            name: String::from(""),
            meta: Meta::default(),
            span: Span::default(),
            props: vec![],
            cst: vec![],
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AstTagNode {
    pub kind: AstNodeKind,
    pub name: String,
    pub component: bool,
    pub self_closing: bool,
    pub meta: Meta,
    pub span: Span,
    pub props: Vec<Prop>,
    pub open: Vec<CstBaseNode>,
    pub close: Vec<CstBaseNode>,
    pub children: Vec<AstChildNode>,
}

impl AstTagNode {
    pub(crate) fn default() -> Self {
        Self {
            kind: AstNodeKind::Tag,
            name: String::from(""),
            component: false,
            self_closing: false,
            meta: Meta::default(),
            span: Span::default(),
            props: vec![],
            open: vec![],
            close: vec![],
            children: vec![],
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AstChildNode {
    TextStatic(AstBaseNode),
    TextExpr(AstBaseNode),
    Declaration(AstDeclarationNode),
    Tag(AstTagNode),
}

impl AstChildNode {
    pub(crate) fn content(&self) -> &str {
        match self {
            AstChildNode::TextStatic(node) => &node.meta.content,
            AstChildNode::TextExpr(node) => &node.meta.content,
            AstChildNode::Declaration(node) => &node.meta.content,
            AstChildNode::Tag(node) => &node.meta.content,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AstBlockNode {
    pub defer: bool,
    pub kind: AstNodeKind,
    pub meta: Meta,
    pub span: Span,
}

impl AstBlockNode {
    pub(crate) fn default(kind: AstNodeKind) -> Self {
        Self {
            defer: true,
            kind,
            meta: Meta::default(),
            span: Span::default(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct AstRootNode {
    pub block_start: AstBlockNode,
    pub block_end: AstBlockNode,
    pub nodes: Vec<AstChildNode>,
}
