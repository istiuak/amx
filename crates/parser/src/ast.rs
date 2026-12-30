use crate::{
    cst::CstBaseNode,
    prop::Prop,
    common::{Meta, Span},
};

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

pub struct AstBaseNode {
    pub kind: AstNodeKind,
    pub span: Span,
    pub meta: Meta,
}

pub struct AstDeclarationNode {
    pub kind: AstNodeKind,
    pub name: String,
    pub meta: Meta,
    pub span: Span,
    pub props: Vec<Prop>,
    pub cst: Vec<CstBaseNode>,
}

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

pub enum AstChildNode {
    TextStatic(AstBaseNode),
    TextExpr(AstBaseNode),
    Declaration(AstDeclarationNode),
    Tag(AstTagNode),
}

pub struct AstFragmentNode {
    pub defer: bool,
    pub kind: AstNodeKind,
    pub meta: Meta,
    pub span: Span,
    pub children: Vec<AstChildNode>,
}

pub struct AstBlockNode {
    pub defer: bool,
    pub kind: AstNodeKind,
    pub meta: Meta,
    pub span: Span,
}
pub struct AstRootNode {
    pub block_start: AstBlockNode,
    pub block_end: AstBlockNode,
    pub fragment: AstFragmentNode,
}
