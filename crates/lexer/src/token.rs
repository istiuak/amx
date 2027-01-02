use serde::Serialize;

#[derive(Debug, PartialEq, Clone, Copy, Serialize)]
pub enum TokenKind {
    BlockStart,
    TextStatic,
    TextExpr,
    OpeningTagStart,
    ClosingTagStart,
    DeclarationStart,
    TagName,
    AttributeName,
    Space,
    Equals,
    AttributeValueStatic,
    AttributeValueExpr,
    TagEnd,
    SelfClosing,
    Unknown,
    BlockEnd,
}

#[derive(Debug, Serialize)]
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
