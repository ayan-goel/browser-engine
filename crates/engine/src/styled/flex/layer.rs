//! A finished slot determines the baseline and the next item. Relative
//! movement changes only the contents published from this layer.
use super::*;
use crate::css::Overflow;
use crate::layout::Placement;

impl ItemBox<'_> {
    pub fn place_layer(
        &self,
        scene: &mut Scene,
        mut layer: Layer,
        top: f64,
        height: f64,
        basis: Option<f64>,
    ) {
        let mut delta = [0., 0.];
        if let Some(edge) = self.edge.filter(|edge| edge.style.relative()) {
            delta = relative::offsets(edge.style, edge.basis, basis);
            let rect = self.border_box(0., height);
            let border = edge.style.border_width;
            let padding = Rect {
                x: rect.x + border.left,
                y: rect.y + border.top,
                width: (rect.width - border.left - border.right).max(0.),
                height: (rect.height - border.top - border.bottom).max(0.),
            };
            // Bind points in local coordinates so append translates
            // nested padding boxes, clips and fallback points just once.
            let clipped = edge.style.overflow() != Overflow::Visible;
            if let Placement::Pending(points) = &mut layer.scene.placement {
                for point in points {
                    point.enclose(padding, clipped);
                }
            }
            if clipped {
                position::clip(&mut layer.scene, 0, 0., padding);
            }
        }
        let [dx, dy] = delta;
        let first = scene.items.len();
        self.paint(scene, top + dy, height, dx);
        atomic::append(scene, layer.scene, dx, top + dy);
        self.close(scene, first);
        // Items order by level even where nothing else positions them.
        if let Some(edge) = self.edge
            && (edge.style.relative() || edge.style.stack_level() > 0)
        {
            let mut bounds = self.border_box(top + dy, height);
            bounds.x += dx;
            stack::mark(scene, first, bounds, self.node);
        }
    }
}
