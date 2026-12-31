//! Pseudo-classes and pseudo-elements by name. A name this engine knows but
//! never satisfies keeps its list valid. An unknown one still discards it.

/// The two generated boxes a selector can name after its subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::css) enum Side {
    Before,
    After,
}

pub(super) enum Part {
    Side(Side),
    /// Real parts of a page that this engine never draws on their own.
    Undrawn,
}

/// The name after two colons, or one of the four that need only one.
pub(super) fn part(name: &str, single: bool) -> Option<Part> {
    Some(match name {
        "before" => Part::Side(Side::Before),
        "after" => Part::Side(Side::After),
        "first-line" | "first-letter" => Part::Undrawn,
        _ if single => return None,
        "placeholder"
        | "selection"
        | "marker"
        | "backdrop"
        | "file-selector-button"
        | "cue"
        | "details-content"
        | "target-text"
        | "spelling-error"
        | "grammar-error"
        | "view-transition"
        | "part"
        | "slotted"
        | "highlight"
        | "view-transition-group"
        | "view-transition-image-pair"
        | "view-transition-old"
        | "view-transition-new"
        | "scroll-marker"
        | "checkmark"
        | "picker"
        | "picker-icon" => Part::Undrawn,
        // Only its own engine prefix is valid in the reference browser.
        name if name.starts_with("-webkit-") => Part::Undrawn,
        _ => return None,
    })
}

/// States that need a pointer, a keyboard, a script or a history. A page
/// drawn once has none of them.
pub(super) fn never(name: &str) -> bool {
    matches!(
        name,
        "hover"
            | "active"
            | "focus"
            | "focus-visible"
            | "focus-within"
            | "visited"
            | "target"
            | "target-within"
            | "fullscreen"
            | "-webkit-full-screen"
            | "modal"
            | "popover-open"
            | "playing"
            | "paused"
            | "seeking"
            | "buffering"
            | "stalled"
            | "muted"
            | "picture-in-picture"
            | "autofill"
            | "-webkit-autofill"
            | "user-valid"
            | "user-invalid"
            | "invalid"
            | "out-of-range"
            | "indeterminate"
            | "current"
            | "past"
            | "future"
            | "host"
            | "active-view-transition"
    )
}
