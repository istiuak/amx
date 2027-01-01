use serde::Serialize;

#[derive(Debug, Serialize)]
pub enum DiagnosticCode {
    MissingCloseParen,
    UnExpectedToken,
    MissingTagEnd,
    MissingCloseQuote,
    MissingAttributeValue,
    MismatchedClosingTag,
    StrayClosingTag,
    MissingClosingTag,
    MissingBlockEnd,
}

#[derive(Debug, Serialize)]
pub enum RepairCode {
    InsertCloseParen,
    RemoveUnknown,
    InsertTagEnd,
    InsertCloseQuote,
    InsertEmptyValue,
    ReplaceClosingTagName,
    RemoveStrayTag,
    InsertClosingTag,
    InsertBlockEnd,
}

#[derive(Debug, Serialize)]
pub struct Remidation {
    pub repair_code: RepairCode,
    pub diagnostic_code: DiagnosticCode,
    pub message: String,
    pub offset: usize,
    pub original_length: usize,
    pub original: String,
    pub replacement: String,
    pub replacement_length: usize,
}
