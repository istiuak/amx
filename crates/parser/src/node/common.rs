use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub(crate) fn default() -> Self {
        Self { start: 0, end: 0 }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Meta {
    pub offset: usize,
    pub length: usize,
    pub content: String,
}

impl Meta {
    pub(crate) fn default() -> Self {
        Self {
            offset: 0,
            length: 0,
            content: String::from(""),
        }
    }
}
