pub(crate) struct Char;

impl Char {
    pub(crate) const NULL: u8 = b'\x00';
    pub(crate) const TAB: u8 = b'\x09';
    pub(crate) const LINE_FEED: u8 = b'\x0A';
    pub(crate) const VERTICAL_TAB: u8 = b'\x0B';
    pub(crate) const FORM_FEED: u8 = b'\x0C';
    pub(crate) const CARRIAGE_RETURN: u8 = b'\x0D';
    pub(crate) const SPACE: u8 = b' ';
    pub(crate) const EXCLAMATION_MARK: u8 = b'!';
    pub(crate) const DOUBLE_QUOTE: u8 = b'"';
    pub(crate) const HASH: u8 = b'#';
    pub(crate) const DOLLAR: u8 = b'$';
    pub(crate) const SINGLE_QUOTE: u8 = b'\'';
    pub(crate) const OPEN_PAREN: u8 = b'(';
    pub(crate) const CLOSE_PAREN: u8 = b')';
    pub(crate) const MINUS: u8 = b'-';
    pub(crate) const DOT: u8 = b'.';
    pub(crate) const SLASH: u8 = b'/';
    pub(crate) const COLON: u8 = b':';
    pub(crate) const LESS_THAN: u8 = b'<';
    pub(crate) const EQUALS: u8 = b'=';
    pub(crate) const GREATER_THAN: u8 = b'>';
    pub(crate) const UNDERSCORE: u8 = b'_';
}
