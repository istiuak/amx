use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct CodeInformation {
    pub verification: bool,
    pub completion: bool,
    pub semantic: bool,
    pub navigation: bool,
}

impl CodeInformation {
    pub(crate) const FULL: Self = Self {
        verification: true,
        completion: true,
        semantic: true,
        navigation: true,
    };
    pub(crate) const VERIFICATION: Self = Self {
        verification: true,
        completion: false,
        semantic: false,
        navigation: false,
    };
    pub(crate) const COMPLETION: Self = Self {
        verification: false,
        completion: true,
        semantic: false,
        navigation: false,
    };
    pub(crate) const NAVIGATION: Self = Self {
        verification: false,
        completion: false,
        semantic: true,
        navigation: true,
    };
}
