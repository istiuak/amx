pub(crate) type Accepts = fn(Option<&str>) -> bool;

pub(crate) struct AttributeRule {
    pub(crate) name: &'static str,
    pub(crate) accepts: &'static [Accepts],
    pub(crate) expects: &'static str,
    pub(crate) follows: &'static [&'static str],
}

pub(crate) struct DeclarationAttribute {
    pub(crate) required: bool,
    pub(crate) attribute: AttributeRule,
}

pub(crate) struct DeclarationRule {
    pub(crate) name: &'static str,
    pub(crate) attributes: &'static [DeclarationAttribute],
}

fn no_value(value: Option<&str>) -> bool {
    value.is_none()
}

fn expr(value: Option<&str>) -> bool {
    value.is_some_and(|text| text.starts_with('('))
}

fn quoted(value: Option<&str>) -> bool {
    value.is_some_and(|text| text.starts_with(['"', '\'']))
}

pub(crate) static DIRECTIVES: &[AttributeRule] = &[
    AttributeRule {
        name: "if",
        accepts: &[expr],
        expects: "(expr)",
        follows: &[],
    },
    AttributeRule {
        name: "elseif",
        accepts: &[expr],
        expects: "(expr)",
        follows: &["if", "elseif"],
    },
    AttributeRule {
        name: "else",
        accepts: &[no_value],
        expects: "no value",
        follows: &["if", "elseif"],
    },
    AttributeRule {
        name: "for",
        accepts: &[expr],
        expects: "(expr)",
        follows: &[],
    },
];

pub(crate) static DECLARATIONS: &[DeclarationRule] = &[
    DeclarationRule {
        name: "doctype",
        attributes: &[DeclarationAttribute {
            required: false,
            attribute: AttributeRule {
                name: "html",
                accepts: &[no_value],
                expects: "no value",
                follows: &[],
            },
        }],
    },
    DeclarationRule {
        name: "html",
        attributes: &[DeclarationAttribute {
            required: true,
            attribute: AttributeRule {
                name: "content",
                accepts: &[quoted, expr],
                expects: "a string or (expr)",
                follows: &[],
            },
        }],
    },
    DeclarationRule {
        name: "ht",
        attributes: &[DeclarationAttribute {
            required: true,
            attribute: AttributeRule {
                name: "content",
                accepts: &[expr],
                expects: "(expr)",
                follows: &[],
            },
        }],
    },
];
