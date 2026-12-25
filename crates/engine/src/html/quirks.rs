//! Which compatibility mode a document type selects. Pages from before
//! style sheets were common leave it out or name an old HTML version.

/// The mode that layout and style follow for one document.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quirks {
    #[default]
    No,
    /// Only the line height quirk applies.
    Limited,
    Full,
}

const EXACT: [&str; 3] = [
    "-//W3O//DTD W3 HTML Strict 3.0//EN//",
    "-/W3C/DTD HTML 4.0 Transitional/EN",
    "HTML",
];

const SYSTEM: &str = "http://www.ibm.com/data/dtd/v11/ibmxhtml1-transitional.dtd";

// Public identifiers of the versions that browsers treated loosely. The
// list and the comparison by prefix come from the Standard.
const OLD: [&str; 55] = [
    "+//Silmaril//dtd html Pro v0r11 19970101//",
    "-//AS//DTD HTML 3.0 asWedit + extensions//",
    "-//AdvaSoft Ltd//DTD HTML 3.0 asWedit + extensions//",
    "-//IETF//DTD HTML 2.0 Level 1//",
    "-//IETF//DTD HTML 2.0 Level 2//",
    "-//IETF//DTD HTML 2.0 Strict Level 1//",
    "-//IETF//DTD HTML 2.0 Strict Level 2//",
    "-//IETF//DTD HTML 2.0 Strict//",
    "-//IETF//DTD HTML 2.0//",
    "-//IETF//DTD HTML 2.1E//",
    "-//IETF//DTD HTML 3.0//",
    "-//IETF//DTD HTML 3.2 Final//",
    "-//IETF//DTD HTML 3.2//",
    "-//IETF//DTD HTML 3//",
    "-//IETF//DTD HTML Level 0//",
    "-//IETF//DTD HTML Level 1//",
    "-//IETF//DTD HTML Level 2//",
    "-//IETF//DTD HTML Level 3//",
    "-//IETF//DTD HTML Strict Level 0//",
    "-//IETF//DTD HTML Strict Level 1//",
    "-//IETF//DTD HTML Strict Level 2//",
    "-//IETF//DTD HTML Strict Level 3//",
    "-//IETF//DTD HTML Strict//",
    "-//IETF//DTD HTML//",
    "-//Metrius//DTD Metrius Presentational//",
    "-//Microsoft//DTD Internet Explorer 2.0 HTML Strict//",
    "-//Microsoft//DTD Internet Explorer 2.0 HTML//",
    "-//Microsoft//DTD Internet Explorer 2.0 Tables//",
    "-//Microsoft//DTD Internet Explorer 3.0 HTML Strict//",
    "-//Microsoft//DTD Internet Explorer 3.0 HTML//",
    "-//Microsoft//DTD Internet Explorer 3.0 Tables//",
    "-//Netscape Comm. Corp.//DTD HTML//",
    "-//Netscape Comm. Corp.//DTD Strict HTML//",
    "-//O'Reilly and Associates//DTD HTML 2.0//",
    "-//O'Reilly and Associates//DTD HTML Extended 1.0//",
    "-//O'Reilly and Associates//DTD HTML Extended Relaxed 1.0//",
    "-//SQ//DTD HTML 2.0 HoTMetaL + extensions//",
    "-//SoftQuad Software//DTD HoTMetaL PRO 6.0::19990601::extensions to HTML 4.0//",
    "-//SoftQuad//DTD HoTMetaL PRO 4.0::19971010::extensions to HTML 4.0//",
    "-//Spyglass//DTD HTML 2.0 Extended//",
    "-//Sun Microsystems Corp.//DTD HotJava HTML//",
    "-//Sun Microsystems Corp.//DTD HotJava Strict HTML//",
    "-//W3C//DTD HTML 3 1995-03-24//",
    "-//W3C//DTD HTML 3.2 Draft//",
    "-//W3C//DTD HTML 3.2 Final//",
    "-//W3C//DTD HTML 3.2//",
    "-//W3C//DTD HTML 3.2S Draft//",
    "-//W3C//DTD HTML 4.0 Frameset//",
    "-//W3C//DTD HTML 4.0 Transitional//",
    "-//W3C//DTD HTML Experimental 19960712//",
    "-//W3C//DTD HTML Experimental 970421//",
    "-//W3C//DTD W3 HTML//",
    "-//W3O//DTD W3 HTML 3.0//",
    "-//WebTechs//DTD Mozilla HTML 2.0//",
    "-//WebTechs//DTD Mozilla HTML//",
];

// Loose without a system identifier and limited with one.
const DEPENDS: [&str; 2] = [
    "-//W3C//DTD HTML 4.01 Frameset//",
    "-//W3C//DTD HTML 4.01 Transitional//",
];

const LIMITED: [&str; 2] = [
    "-//W3C//DTD XHTML 1.0 Frameset//",
    "-//W3C//DTD XHTML 1.0 Transitional//",
];

impl Quirks {
    /// Read the text between `<!doctype` and `>`.
    pub(super) fn of(text: &str) -> Self {
        let Some((public, system)) = identifiers(text) else {
            return Self::Full;
        };
        if system.is_some_and(|id| id.eq_ignore_ascii_case(SYSTEM)) {
            return Self::Full;
        }
        let Some(public) = public else {
            return Self::No;
        };
        let starts = |names: &[&str]| {
            names.iter().any(|name| {
                public
                    .get(..name.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(name))
            })
        };
        let bare = system.is_none_or(str::is_empty);
        if EXACT.iter().any(|id| public.eq_ignore_ascii_case(id))
            || starts(&OLD)
            || bare && starts(&DEPENDS)
        {
            Self::Full
        } else if starts(&LIMITED) || starts(&DEPENDS) {
            Self::Limited
        } else {
            Self::No
        }
    }
}

type Identifiers<'a> = (Option<&'a str>, Option<&'a str>);

/// The public and system identifiers, or nothing for a document type that
/// is malformed or not HTML. Both of those force quirks.
fn identifiers(text: &str) -> Option<Identifiers<'_>> {
    let space = |c: char| c.is_ascii_whitespace();
    let (name, rest) = text.split_at(text.find(space).unwrap_or(text.len()));
    if !name.eq_ignore_ascii_case("html") {
        return None;
    }
    let rest = rest.trim_start_matches(space);
    if rest.is_empty() {
        return Some((None, None));
    }
    let (keyword, mut rest) = rest.split_at_checked(6)?;
    if keyword.eq_ignore_ascii_case("system") {
        return Some((None, Some(quoted(&mut rest)?)));
    }
    if !keyword.eq_ignore_ascii_case("public") {
        return None;
    }
    let public = quoted(&mut rest)?;
    if rest.trim_start_matches(space).is_empty() {
        return Some((Some(public), None));
    }
    Some((Some(public), Some(quoted(&mut rest)?)))
}

fn quoted<'a>(rest: &mut &'a str) -> Option<&'a str> {
    let text = rest.trim_start_matches(|c: char| c.is_ascii_whitespace());
    let quote = text.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let (value, tail) = text[1..].split_once(quote)?;
    *rest = tail;
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_types_select_a_mode() {
        for (text, expected) in [
            ("html", Quirks::No),
            ("HTML", Quirks::No),
            ("html SYSTEM 'about:legacy-compat'", Quirks::No),
            ("html PUBLIC \"-//W3C//DTD HTML 4.01//EN\"", Quirks::No),
            (
                "html PUBLIC '-//W3C//DTD XHTML 1.0 Strict//EN' ''",
                Quirks::No,
            ),
            (
                "html PUBLIC '-//w3c//dtd xhtml 1.0 transitional//EN' 'x'",
                Quirks::Limited,
            ),
            (
                "html PUBLIC '-//W3C//DTD HTML 4.01 Transitional//EN' 'x'",
                Quirks::Limited,
            ),
            (
                "html PUBLIC '-//W3C//DTD HTML 4.01 Transitional//EN' ''",
                Quirks::Full,
            ),
            (
                "html PUBLIC '-//W3C//DTD HTML 4.01 Transitional//EN'",
                Quirks::Full,
            ),
            ("html PUBLIC '-//W3C//DTD HTML 3.2 Final//EN'", Quirks::Full),
            ("html PUBLIC 'html'", Quirks::Full),
            ("html PUBLIC 'html5'", Quirks::No),
            ("", Quirks::Full),
            ("svg", Quirks::Full),
            ("html5", Quirks::Full),
            ("html foo", Quirks::Full),
            ("html PUBLIC", Quirks::Full),
            ("html PUBLIC 'open", Quirks::Full),
            ("html PUBLIC 'a' b", Quirks::Full),
            (
                "html SYSTEM 'HTTP://www.ibm.com/data/dtd/v11/ibmxhtml1-transitional.dtd'",
                Quirks::Full,
            ),
            ("html é", Quirks::Full),
            ("html ééé", Quirks::Full),
        ] {
            assert_eq!(Quirks::of(text), expected, "{text}");
        }
    }
}
