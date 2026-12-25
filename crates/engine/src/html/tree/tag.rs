//! Element names that tree construction treats specially. Each open element
//! keeps its tag, so scope checks compare one byte instead of strings.

macro_rules! tags {
    ($($tag:ident $name:literal)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Tag {
            $($tag,)*
            /// A name without a rule of its own. Compare the element's name.
            Other,
            /// SVG without a rule of its own, and the `svg` element.
            SvgOther,
            /// The same for MathML.
            MathOther,
            /// MathML that directly contains text, such as `mi`.
            MathText,
            /// An `annotation-xml` that holds no HTML.
            MathXml,
            /// Foreign elements whose content is HTML.
            HtmlPoint,
        }

        // INVARIANT: sorted by name, since `STARTS` marks one range per letter.
        const NAMES: &[(&str, Tag)] = &[$(($name, Tag::$tag),)*];
    };
}

tags! {
    A "a" Address "address" Applet "applet" Area "area" Article "article" Aside "aside"
    B "b" Base "base" Basefont "basefont" Bgsound "bgsound" Big "big"
    Blockquote "blockquote" Body "body" Br "br" Button "button"
    Caption "caption" Center "center" Code "code" Col "col" Colgroup "colgroup"
    Dd "dd" Details "details" Dialog "dialog" Dir "dir" Div "div" Dl "dl" Dt "dt"
    Em "em" Embed "embed"
    Fieldset "fieldset" Figcaption "figcaption" Figure "figure" Font "font" Footer "footer"
    Form "form" Frame "frame" Frameset "frameset"
    H1 "h1" H2 "h2" H3 "h3" H4 "h4" H5 "h5" H6 "h6"
    Head "head" Header "header" Hgroup "hgroup" Hr "hr" Html "html"
    I "i" Iframe "iframe" Image "image" Img "img" Input "input"
    Keygen "keygen" Li "li" Link "link" Listing "listing"
    Main "main" Marquee "marquee" Menu "menu" Meta "meta"
    Nav "nav" Nobr "nobr" Noembed "noembed" Noframes "noframes" Noscript "noscript"
    Object "object" Ol "ol" Optgroup "optgroup" Option "option"
    P "p" Param "param" Plaintext "plaintext" Pre "pre"
    Rb "rb" Rp "rp" Rt "rt" Rtc "rtc" Ruby "ruby"
    S "s" Script "script" Search "search" Section "section" Select "select" Small "small"
    Source "source" Strike "strike" Strong "strong" Style "style" Summary "summary"
    Table "table" Tbody "tbody" Td "td" Template "template" Textarea "textarea"
    Tfoot "tfoot" Th "th" Thead "thead" Title "title" Tr "tr" Track "track" Tt "tt"
    U "u" Ul "ul" Wbr "wbr" Xmp "xmp"
}

/// Where the names of each initial letter begin. Every tag on a page is looked
/// up, and comparing only a few names keeps that below the cost of a node.
const STARTS: [u8; 27] = {
    let mut starts = [0; 27];
    let mut letter = 0;
    let mut at = 0;
    while letter < 26 {
        while at < NAMES.len() && NAMES[at].0.as_bytes()[0] < b'a' + letter as u8 {
            at += 1;
        }
        starts[letter] = at as u8;
        letter += 1;
    }
    starts[26] = NAMES.len() as u8;
    starts
};

/// Where a search of the open elements must stop.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    Default,
    List,
    Button,
    Table,
}

impl Scope {
    pub fn stops(self, tag: Tag) -> bool {
        use Tag::*;
        match (self, tag) {
            (_, Html | Table | Template) => true,
            (Self::Table, _) => false,
            (_, MathText | MathXml | HtmlPoint) => true,
            (_, Applet | Caption | Td | Th | Marquee | Object | Select) => true,
            (Self::List, Ol | Ul) | (Self::Button, Button) => true,
            _ => false,
        }
    }
}

impl Tag {
    pub fn of(name: &str) -> Self {
        let Some(letter @ b'a'..=b'z') = name.bytes().next() else {
            return Self::Other;
        };
        let letter = usize::from(letter - b'a');
        NAMES[usize::from(STARTS[letter])..usize::from(STARTS[letter + 1])]
            .iter()
            .find(|(known, _)| *known == name)
            .map_or(Self::Other, |&(_, tag)| tag)
    }

    /// The name of an element that the parser supplies itself.
    pub fn name(self) -> &'static str {
        debug_assert!(self != Self::Other);
        NAMES[self as usize].0
    }

    /// Whether content of this element follows the foreign rules first.
    pub fn foreign(self) -> bool {
        use Tag::*;
        matches!(self, SvgOther | MathOther | MathText | MathXml | HtmlPoint)
    }

    pub fn heading(self) -> bool {
        use Tag::*;
        matches!(self, H1 | H2 | H3 | H4 | H5 | H6)
    }

    pub fn formatting(self) -> bool {
        use Tag::*;
        matches!(
            self,
            A | B | Big | Code | Em | Font | I | Nobr | S | Small | Strike | Strong | Tt | U
        )
    }

    /// The Standard's special category, which stops an unmatched end tag.
    pub fn special(self) -> bool {
        use Tag::*;
        !(self.formatting()
            || matches!(
                self,
                Optgroup
                    | Option
                    | Rb
                    | Rp
                    | Rt
                    | Rtc
                    | Ruby
                    | Image
                    | Other
                    | SvgOther
                    | MathOther
            ))
    }

    /// End tags that the Standard supplies before closing an outer element.
    pub fn implied_end(self) -> bool {
        use Tag::*;
        matches!(
            self,
            Dd | Dt | Li | Optgroup | Option | P | Rb | Rp | Rt | Rtc
        )
    }

    pub fn row_group(self) -> bool {
        matches!(self, Self::Tbody | Self::Tfoot | Self::Thead)
    }

    pub fn cell(self) -> bool {
        matches!(self, Self::Td | Self::Th)
    }

    /// Children of these move in front of the table unless they belong there.
    pub fn table_part(self) -> bool {
        self.row_group() || matches!(self, Self::Table | Self::Tr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_found_and_named_back() {
        assert!(NAMES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for &(name, tag) in NAMES {
            assert_eq!(Tag::of(name), tag);
            assert_eq!(tag.name(), name);
        }
        for name in ["", "span", "aa", "xmpp", "TABLE"] {
            assert_eq!(Tag::of(name), Tag::Other);
        }
    }
}
