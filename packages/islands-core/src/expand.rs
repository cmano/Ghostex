//! Making one island bigger while the others stay in view, the way VS Code's editor groups do on a
//! double click. It only sets widths and shares, so dragging a gap afterwards works as ever.

use crate::model::{Lane, Width};

/// How much of the lane's width, and of its column's height, the expanded island gets.
const EXPANDED: f32 = 0.65;

/// Width shares of `n` columns, with the one at `at` expanded. One column has all of it.
fn shares(n: usize, at: usize) -> Vec<f32> {
    if n < 2 {
        return vec![1.0; n];
    }
    let other = (1.0 - EXPANDED) / (n - 1) as f32;
    (0..n)
        .map(|i| if i == at { EXPANDED } else { other })
        .collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.005
}

impl Lane {
    /// Expands the focused island; when it is expanded already, makes every island even.
    /// Returns whether there was anything to resize.
    pub(crate) fn toggle_expand(&mut self) -> bool {
        let (columns, focus) = (self.columns.len(), self.focus);
        let Some(stack) = self.columns.get(focus.col).map(|c| c.tiles.len()) else {
            return false;
        };
        if columns < 2 && stack < 2 {
            return false;
        }
        let widths = shares(columns, focus.col);
        // Heights are shares of the column's own total, so these are scaled to average 1.
        let heights: Vec<f32> = shares(stack, focus.tile)
            .into_iter()
            .map(|s| if stack < 2 { s } else { s * stack as f32 })
            .collect();
        let sized = columns < 2
            || self
                .columns
                .iter()
                .zip(&widths)
                .all(|(c, want)| matches!(c.width, Width::Dragged(have) if close(have, *want)));
        let stacked = stack < 2
            || self.columns[focus.col]
                .tiles
                .iter()
                .zip(&heights)
                .all(|(t, want)| close(t.share, *want));
        let even = sized && stacked;
        for (i, column) in self.columns.iter_mut().enumerate() {
            column.width = if even || columns < 2 {
                Width::Auto
            } else {
                Width::Dragged(widths[i])
            };
            for (j, tile) in column.tiles.iter_mut().enumerate() {
                tile.share = match heights.get(j) {
                    Some(height) if !even && i == focus.col => *height,
                    _ => 1.0,
                };
            }
        }
        true
    }
}
