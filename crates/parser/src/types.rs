pub struct Span {
    pub start: usize,
    pub end: usize,
}

pub struct Meta {
    pub offset: usize,
    pub length: usize,
    pub content: String,
}

pub enum NodeKind {
    BlockStart,
    BlockEnd,
}

pub struct Fragment {}

pub struct Block {
    pub defer: bool,
    pub kind: NodeKind,
    pub meta: Meta,
    pub span: Span,
}
pub struct Root {
    pub block_start: Block,
    pub block_end: Block,
    pub fragment: Fragment,
}
