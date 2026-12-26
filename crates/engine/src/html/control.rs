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
    /// One shown choice, or a list of several.
    Select,
    List,
    Area,
    Hidden,
}

impl Control {
    /// Zero denotes a closed choice. Bound intrinsic height here so that
    /// both default styling and painting fall back to the same control.
    pub fn list_rows(attrs: &BTreeMap<String, String>) -> u16 {
        let rows = attrs.get("size").and_then(|n| n.trim().parse().ok());
        let rows = rows.filter(|n| (1..=256).contains(n));
        if attrs.contains_key("multiple") {
            rows.unwrap_or(4)
        } else {
            rows.filter(|&n| n > 1).unwrap_or(0)
        }
    }

    pub fn read(name: &str, attrs: &BTreeMap<String, String>) -> Option<Self> {
        match name {
            "button" => return Some(Self::Button),
            "textarea" => return Some(Self::Area),
            "select" => {
                let several = Self::list_rows(attrs) > 0;
                return Some(if several { Self::List } else { Self::Select });
            }
            "input" => {}
            _ => return None,
        }
        let kind = attrs.get("type").map_or("text", String::as_str);
        // Match only reviewed types. Treating every unknown type as text
        // could expose a value belonging to an unsupported control.
        [
            ("text", Self::Field),
            ("email", Self::Field),
            ("search", Self::Field),
            ("tel", Self::Field),
            ("url", Self::Field),
            ("number", Self::Field),
            ("password", Self::Password),
            ("checkbox", Self::Checkbox),
            ("radio", Self::Radio),
            ("submit", Self::Submit),
            ("button", Self::Button),
            ("reset", Self::Button),
            ("hidden", Self::Hidden),
        ]
        .into_iter()
        .find_map(|(key, role)| kind.eq_ignore_ascii_case(key).then_some(role))
    }
}
