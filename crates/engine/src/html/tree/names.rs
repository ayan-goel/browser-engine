//! Names that SVG and MathML write in mixed case. The tokenizer lowercases
//! every name, and the Standard lists the ones to restore.

const ELEMENTS: [&str; 37] = [
    "altGlyph",
    "altGlyphDef",
    "altGlyphItem",
    "animateColor",
    "animateMotion",
    "animateTransform",
    "clipPath",
    "feBlend",
    "feColorMatrix",
    "feComponentTransfer",
    "feComposite",
    "feConvolveMatrix",
    "feDiffuseLighting",
    "feDisplacementMap",
    "feDistantLight",
    "feDropShadow",
    "feFlood",
    "feFuncA",
    "feFuncB",
    "feFuncG",
    "feFuncR",
    "feGaussianBlur",
    "feImage",
    "feMerge",
    "feMergeNode",
    "feMorphology",
    "feOffset",
    "fePointLight",
    "feSpecularLighting",
    "feSpotLight",
    "feTile",
    "feTurbulence",
    "foreignObject",
    "glyphRef",
    "linearGradient",
    "radialGradient",
    "textPath",
];

const ATTRIBUTES: [&str; 58] = [
    "attributeName",
    "attributeType",
    "baseFrequency",
    "baseProfile",
    "calcMode",
    "clipPathUnits",
    "diffuseConstant",
    "edgeMode",
    "filterUnits",
    "glyphRef",
    "gradientTransform",
    "gradientUnits",
    "kernelMatrix",
    "kernelUnitLength",
    "keyPoints",
    "keySplines",
    "keyTimes",
    "lengthAdjust",
    "limitingConeAngle",
    "markerHeight",
    "markerUnits",
    "markerWidth",
    "maskContentUnits",
    "maskUnits",
    "numOctaves",
    "pathLength",
    "patternContentUnits",
    "patternTransform",
    "patternUnits",
    "pointsAtX",
    "pointsAtY",
    "pointsAtZ",
    "preserveAlpha",
    "preserveAspectRatio",
    "primitiveUnits",
    "refX",
    "refY",
    "repeatCount",
    "repeatDur",
    "requiredExtensions",
    "requiredFeatures",
    "specularConstant",
    "specularExponent",
    "spreadMethod",
    "startOffset",
    "stdDeviation",
    "stitchTiles",
    "surfaceScale",
    "systemLanguage",
    "tableValues",
    "targetX",
    "targetY",
    "textLength",
    "viewBox",
    "viewTarget",
    "xChannelSelector",
    "yChannelSelector",
    "zoomAndPan",
];

const MATH: [&str; 1] = ["definitionURL"];

/// Start tags that no drawing or formula contains. Browsers close the
/// foreign content instead of hiding the rest of the page inside it.
const BREAKOUT: [&str; 44] = [
    "b",
    "big",
    "blockquote",
    "body",
    "br",
    "center",
    "code",
    "dd",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "hr",
    "i",
    "img",
    "li",
    "listing",
    "menu",
    "meta",
    "nobr",
    "ol",
    "p",
    "pre",
    "ruby",
    "s",
    "small",
    "span",
    "strike",
    "strong",
    "sub",
    "sup",
    "table",
    "tt",
    "u",
    "ul",
    "var",
];

fn restore(names: &[&'static str], name: &mut String) -> bool {
    match names.iter().find(|known| known.eq_ignore_ascii_case(name)) {
        Some(known) => {
            (*known).clone_into(name);
            true
        }
        None => false,
    }
}

pub(super) fn breaks_out(name: &str) -> bool {
    BREAKOUT.binary_search(&name).is_ok()
}

pub(super) fn element(name: &mut String) {
    restore(&ELEMENTS, name);
}

pub(super) fn attributes(attributes: &mut super::Attributes, svg: bool) {
    let names: &[&str] = if svg { &ATTRIBUTES } else { &MATH };
    // Most attributes need no change, so the map is only rebuilt in part.
    let found: Vec<_> = attributes
        .keys()
        .filter(|key| names.iter().any(|known| known.eq_ignore_ascii_case(key)))
        .cloned()
        .collect();
    for mut key in found {
        if let Some(value) = attributes.remove(&key) {
            restore(names, &mut key);
            attributes.insert(key, value);
        }
    }
}

#[test]
fn every_list_can_be_searched() {
    assert!(BREAKOUT.is_sorted());
    for name in ELEMENTS.iter().chain(&ATTRIBUTES).chain(&MATH) {
        assert!(name.bytes().any(|b| b.is_ascii_uppercase()), "{name}");
    }
    let mut name = "foreignobject".to_owned();
    element(&mut name);
    assert_eq!(name, "foreignObject");
}
