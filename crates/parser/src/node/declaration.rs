#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Declaration {
    Render,
    Doctype,
}

impl Declaration {
    pub(crate) fn from_name(name: &str) -> Option<Declaration> {
        let lower = name.to_ascii_lowercase();

        match lower.as_str() {
            "render" => Some(Declaration::Render),
            "doctype" => Some(Declaration::Doctype),
            _ => None,
        }
    }
}
