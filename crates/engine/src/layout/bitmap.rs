//! Local source placement. The surrounding content box and hit region
//! stay at full precision even after translations and scrolling.
use super::Rect;

/// Single precision keeps a fitted picture inside the existing paint
/// payload. Storing absolute page positions here would lose subpixel
/// detail on long documents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BitmapRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl From<Rect> for BitmapRect {
    fn from(rect: Rect) -> Self {
        Self {
            x: rect.x as f32,
            y: rect.y as f32,
            width: rect.width as f32,
            height: rect.height as f32,
        }
    }
}

impl From<BitmapRect> for Rect {
    fn from(rect: BitmapRect) -> Self {
        Self {
            x: rect.x.into(),
            y: rect.y.into(),
            width: rect.width.into(),
            height: rect.height.into(),
        }
    }
}
