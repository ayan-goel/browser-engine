//! Static fixture roles shared by element defaults and styled layout.
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Control {
    Field,
    Password,
    Checkbox,
    Radio,
    Submit,
    Button,
    Hidden,
}

impl Control {
    pub fn read(name: &str, attrs: &BTreeMap<String, String>) -> Option<Self> {
        match name {
            "button" => return Some(Self::Button),
            "input" => {}
            _ => return None,
        }
        let kind = attrs.get("type").map_or("text", String::as_str);
        // Match only reviewed types. Treating every unknown type as text
        // could expose a value belonging to an unsupported control.
        [
            ("text", Self::Field),
            ("password", Self::Password),
            ("checkbox", Self::Checkbox),
            ("radio", Self::Radio),
            ("submit", Self::Submit),
            ("button", Self::Button),
            ("hidden", Self::Hidden),
        ]
        .into_iter()
        .find_map(|(key, role)| kind.eq_ignore_ascii_case(key).then_some(role))
    }
}
