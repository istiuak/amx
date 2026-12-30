use crate::{
    common::{Meta, Span},
    cst::CstBaseNode,
    prop::Prop,
};

#[derive(Debug)]
pub enum AstNodeKind {
    Root,
    BlockStart,
    BlockEnd,
    Fragment,
    TextStatic,
    TextExpr,
    Declaration,
    Tag,
}

#[derive(Debug)]
pub struct AstBaseNode {
    pub kind: AstNodeKind,
    pub span: Span,
    pub meta: Meta,
}

#[derive(Debug)]
pub struct AstDeclarationNode {
    pub kind: AstNodeKind,
    pub name: String,
    pub meta: Meta,
    pub span: Span,
    pub props: Vec<Prop>,
    pub cst: Vec<CstBaseNode>,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub enum AstChildNode {
    TextStatic(AstBaseNode),
    TextExpr(AstBaseNode),
    Declaration(AstDeclarationNode),
    Tag(AstTagNode),
}

#[derive(Debug)]
pub struct AstFragmentNode {
    pub defer: bool,
    pub kind: AstNodeKind,
    pub meta: Meta,
    pub span: Span,
    pub children: Vec<AstChildNode>,
}

#[derive(Debug)]
pub struct AstBlockNode {
    pub defer: bool,
    pub kind: AstNodeKind,
    pub meta: Meta,
    pub span: Span,
}

#[derive(Debug)]
pub struct AstRootNode {
    pub block_start: AstBlockNode,
    pub block_end: AstBlockNode,
    pub fragment: AstFragmentNode,
}
