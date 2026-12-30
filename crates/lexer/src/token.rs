#[derive(Debug)]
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

#[derive(Debug)]
pub struct Token<'a> {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
    pub content: &'a str,
}

impl<'a> Token<'a> {
    pub fn new(kind: TokenKind, start: usize, end: usize, content: &'a str) -> Token {
        return Token {
            kind,
            start,
            end,
            content,
        };
    }
}
