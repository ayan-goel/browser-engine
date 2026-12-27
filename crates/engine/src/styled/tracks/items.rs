//! Boxes against their areas. Widths settle before formatting. Heights
//! settle here only if the area already has its final size.
use super::demand::{Demand, Floor};
use super::*;
use std::ops::Range;

/// Use final areas when an item depends on its row or column edges.
pub(in crate::styled) fn explicit<'a>(parent: Entry<'a>, input: &'a Input<'a>) -> bool {
    let style = parent.inherited;
    let flex = style.flex();
    let aligned = |v| !matches!(v, Align::Auto | Align::Normal | Align::Stretch);
    style.grid().is_some()
        || flex.justify != Content::Normal
        || flex.lines != Content::Normal
        || aligned(flex.items)
        || parent.children(input).iter().any(|child| {
            // Text reports its parent, whose own placement is not an item's.
            input.styles.get(&child.id).is_some_and(|style| {
                !style.positioned()
                    && (style.flex().order != 0
                        || style.relative()
                        || aligned(style.flex().own)
                        || style.grid().is_some_and(Grid::is_item))
            })
        })
}

// Layout sums contributions, so one absurd size must not reach infinity.
const MAX_SIZE: f64 = 1e12;

fn clamp(size: f64) -> f64 {
    size.clamp(-MAX_SIZE, MAX_SIZE)
}

pub(super) fn widths(
    items: &[ItemBox<'_>],
    children: &[Entry<'_>],
    areas: &[Area],
    sizes: &atomic::Sizes,
) -> Vec<Demand> {
    let demand = |(item, area): (&ItemBox<'_>, &Area)| {
        let content = sizes.boxes[&children[item.range.start].id];
        let outer = item.cross_contribution(content);
        let (mut minimum, mut floor) = (outer.minimum, Floor::Content(0.));
        if let Some(edge) = item.edge {
            // Percentages wait for the column that this sizing decides.
            let edge = InlineBox { basis: 0., ..edge };
            let edges = edge.left() + edge.right();
            let cyclic = !matches!(edge.style.width(), Length::Auto | Length::Px(_));
            if item.image.is_some() && cyclic {
                // CSS Sizing 3 §5.2.2. A picture that follows its column
                // must not hold the column open at its natural width.
                minimum = edge.style.width_range(None).min.max(0.) + edges;
            }
            floor = if edge.style.intrinsic_width().is_some() {
                Floor::Fixed(minimum)
            } else if edge.style.auto_min_width() {
                Floor::Content(edges)
            } else {
                Floor::Fixed(edge.style.width_range(None).min + edges)
            };
        }
        Demand {
            range: area[0].clone(),
            floor,
            minimum: clamp(minimum),
            preferred: clamp(outer.preferred),
        }
    };
    items.iter().zip(areas).map(demand).collect()
}

/// Set the final width and position of an item inside its columns.
pub(super) fn fit(
    item: &mut ItemBox<'_>,
    slot: Range<f64>,
    default: Align,
    style: Option<&Computed>,
    content: Widths,
) {
    // The shared collector reads alignment for a flex line. Replaced boxes
    // keep their size here unless an author asks them to stretch.
    let own = style
        .and_then(Computed::grid)
        .map_or(Align::Auto, |g| g.own);
    let mut inline = if own == Align::Auto { default } else { own };
    if item.replaced && inline == Align::Normal {
        inline = Align::Start;
    }
    if item.replaced && item.align == Align::Normal {
        item.align = Align::Start;
    }
    item.column = false;
    let area = slot.end - slot.start;
    let mut declared = None;
    if let Some(edge) = &mut item.edge {
        edge.basis = area;
        declared = edge.style.content_width(Some(area));
        item.wide = edge.style.width_range(Some(area));
    }
    let (left, right) = item.edge.map_or((0., 0.), |e| (e.left(), e.right()));
    let available = area - left - right;
    let stretches = matches!(inline, Align::Normal | Align::Stretch);
    let width = declared.unwrap_or_else(|| {
        if stretches && item.main_autos() == (false, false) {
            available.max(0.)
        } else if let (Some(edge), Some(picture)) = (item.edge, item.image) {
            let block = Block::viewport(area);
            picture.size(edge.style, &block, Phase::Place).0
        } else if item.replaced {
            content.preferred
        } else {
            content.fit(available)
        }
    });
    item.width = item.wide.fit(width);
    // Baselines have no inline counterpart in horizontal text.
    let shift = flex::shift(inline, item.main_autos(), available - item.width, 0., false);
    item.x = slot.start + left + shift;
}

/// Resolve heights against the item's rows, or against nothing while
/// those still depend on it.
pub(super) fn raise(item: &mut ItemBox<'_>, area: Option<f64>) {
    let Some(edge) = item.edge else {
        return;
    };
    let mut block = Block::viewport(edge.basis);
    block.height = area;
    item.tall = edge.style.height_range(edge.basis, area);
    item.height = block.dimensions(edge.style, Phase::Place).1;
    if let Some(picture) = item.image
        && item.align != Align::Stretch
        && edge.style.width() == Length::Auto
    {
        // Limits on either axis scale an automatic picture as a whole.
        let (width, height) = picture.size(edge.style, &block, Phase::Place);
        if width == item.width {
            item.height = Some(height);
        }
    }
}
