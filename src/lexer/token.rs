#[derive(Debug)]
pub enum TokenKind {
    BlockStart,
    BlockEnd,
}

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
    pub content: String,
}

impl Token {
    pub fn new(kind: TokenKind, start: usize, end: usize, content: String) -> Token {
        return Token {
            kind,
            start,
            end,
            content,
        };
    }
}
