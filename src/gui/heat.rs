//! One row of cells per core, brighter where the core was busier.

use gpui::{Bounds, Hsla, IntoElement, Pixels, Styled, Window, canvas, fill, point, px, size};

const GAP: Pixels = px(2.0);
const MAX_RADIUS: Pixels = px(3.0);
/// Keeps an idle core visible as a row.
const IDLE_OPACITY: f32 = 0.08;
const EMPTY_OPACITY: f32 = 0.4;

pub struct HeatMap {
    pub rows: Vec<Vec<Option<f64>>>,
    pub hot: Hsla,
    pub empty: Hsla,
    /// Horizontal position of the time cursor, from 0 to 1.
    pub marker: Option<(f64, Hsla)>,
}

impl HeatMap {
    pub fn into_element(self) -> impl IntoElement {
        canvas(|_, _, _| (), move |bounds, (), window, _| self.paint(bounds, window)).size_full()
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let columns = self.rows.first().map_or(0, Vec::len);
        if columns == 0 {
            return;
        }
        let slot = size(bounds.size.width / columns as f32, bounds.size.height / self.rows.len() as f32);
        let cell = size((slot.width - GAP).max(px(1.0)), (slot.height - GAP).max(px(1.0)));
        let radius = MAX_RADIUS.min(cell.width / 2.0).min(cell.height / 2.0);
        for (row, values) in self.rows.iter().enumerate() {
            for (column, value) in values.iter().enumerate() {
                let corner = point(
                    bounds.left() + slot.width * column as f32,
                    bounds.top() + slot.height * row as f32,
                );
                let color = self.color(*value);
                window.paint_quad(fill(Bounds::new(corner, cell), color).corner_radii(radius));
            }
        }
        if let Some((position, color)) = self.marker {
            let left = bounds.left() + bounds.size.width * position as f32;
            let line = Bounds::new(point(left, bounds.top()), size(px(1.0), bounds.size.height));
            window.paint_quad(fill(line, color));
        }
    }

    fn color(&self, value: Option<f64>) -> Hsla {
        match value {
            Some(ratio) => {
                self.hot.opacity(IDLE_OPACITY + (1.0 - IDLE_OPACITY) * ratio.clamp(0.0, 1.0) as f32)
            }
            None => self.empty.opacity(EMPTY_OPACITY),
        }
    }
}
