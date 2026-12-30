#[derive(Debug)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}


#[derive(Debug)]
pub struct Meta {
    pub offset: usize,
    pub length: usize,
    pub content: String,
}
