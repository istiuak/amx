use crate::node::{Prop, PropKind};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Directive {
    If,
    ElseIf,
    Else,
    For,
}

impl Directive {
    pub(crate) fn of(prop: &Prop) -> Option<Directive> {
        if !Directive::is_directive(prop) {
            return None;
        }

        match prop.name.as_str() {
            "if" => Some(Directive::If),
            "elseif" => Some(Directive::ElseIf),
            "else" => Some(Directive::Else),
            "for" => Some(Directive::For),
            _ => None,
        }
    }

    pub(crate) fn is_directive(prop: &Prop) -> bool {
        matches!(
            prop.kind,
            PropKind::FlagDirective | PropKind::ValueDirective
        )
    }

    pub(crate) fn is_unknown(prop: &Prop) -> bool {
        Directive::is_directive(prop) && Directive::of(prop).is_none()
    }
}
