use serde::Serialize;

#[derive(Debug, Serialize)]
pub enum DiagnosticCode {
    MissingCloseParen,
    UnExpectedToken,
    MissingTagEnd,
    StrayClosingTag,
    MismatchedClosingTag,
    MissingClosingTag,
    MissingBlockEnd,

    MissingCloseQuote,
    UnquotedAttributeValue,
    MissingAttributeValue,
    UnknownDirective,
    EventHandlerNotAllowed,
    InvalidDirective,
}

#[derive(Debug, Serialize)]
pub enum RepairCode {
    InsertCloseParen,
    RemoveUnknown,
    InsertTagEnd,
    RemoveStrayTag,
    ReplaceClosingTagName,
    InsertClosingTag,
    InsertBlockEnd,

    InsertCloseQuote,
    ReplaceUnquotedValue,
    InsertEmptyValue,
    RemoveUnknownDirective,
    RemoveEventHandler,
    RemoveInvalidDirective,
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
