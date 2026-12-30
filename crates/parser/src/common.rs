pub struct Span {
    pub start: usize,
    pub end: usize,
}

pub struct Meta {
    pub offset: usize,
    pub length: usize,
    pub content: String,
}
