/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/table.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Sortable, clickable data table on top of egui_extras.           */
/*                                                                            */
/* ************************************************************************** */

//! Sortable, clickable data table on top of egui_extras.

use crate::i18n::tr;
use crate::theme::*;
use eframe::egui::{self, Align, Layout, RichText, Sense, Ui};
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as ic;
use std::collections::HashMap;

/// Sort state per table id: (column, ascending).
pub type SortState = HashMap<String, (usize, bool)>;

/// Column definition: header and relative width (`0.0` = take the remaining space).
/// Widths are scaled to the space the table has, so every table fits the window.
pub type Col<'a> = (&'a str, f32);

pub struct TableSpec<'a> {
    pub id: &'a str,
    pub cols: &'a [Col<'a>],
    pub height: f32,
    pub row_h: f32,
    /// Column left out (the others keep their numbers); never the last one.
    pub hide: Option<usize>,
}

impl<'a> TableSpec<'a> {
    pub fn new(id: &'a str, cols: &'a [Col<'a>], height: f32) -> Self {
        TableSpec { id, cols, height, row_h: 28.0, hide: None }
    }

    /// Show the column with administrator buttons only where there are any.
    pub fn admin_col(mut self, i: usize) -> Self {
        self.hide = (!crate::app::exec::ADMIN).then_some(i);
        self
    }

    /// Visible columns with their numbers.
    fn shown(&self) -> impl Iterator<Item = (usize, &'a Col<'a>)> {
        let hide = self.hide;
        self.cols.iter().enumerate().filter(move |(i, _)| Some(*i) != hide)
    }
}

/// Draw `rows`; `key` gives the sort key of a column, `cell` draws a cell.
/// Returns the row that was clicked.
pub fn table<'r, T>(
    ui: &mut Ui,
    spec: &TableSpec,
    sort: &mut SortState,
    mut rows: Vec<&'r T>,
    key: impl Fn(&T, usize) -> String,
    mut cell: impl FnMut(&mut Ui, usize, &T),
) -> Option<&'r T> {
    let st = sort.get(spec.id).copied();
    if let Some((c, asc)) = st {
        rows.sort_by_cached_key(|r| key(r, c));
        if !asc {
            rows.reverse();
        }
    }
    let (mut clicked, mut new_sort) = (None, None);
    let tb = builder(ui, spec);
    tb.header(30.0, |mut h| {
        for (i, (name, _)) in spec.shown() {
            h.col(|ui| {
                if header_cell(ui, name, st, i) {
                    new_sort = Some(i);
                }
            });
        }
    })
    .body(|body| {
        body.rows(spec.row_h, rows.len(), |mut row| {
            let item = rows[row.index()];
            for (c, _) in spec.shown() {
                row.col(|ui| cell(ui, c, item));
            }
            if row.response().clicked() {
                clicked = Some(item);
            }
        });
    });
    if let Some(c) = new_sort {
        let v = match st {
            Some((p, asc)) if p == c => (c, !asc),
            _ => (c, false),
        };
        sort.insert(spec.id.to_string(), v);
    }
    clicked
}

/// Share given to a `0.0` (remainder) column when the widths are scaled.
const REMAINDER_SHARE: f32 = 180.0;
const MIN_COL: f32 = 40.0;

/// Fit the requested widths into `avail`: every column is scaled by the same factor; the last
/// (or any `0.0`) column takes what is left. Returns the widths of the non-remainder columns.
pub fn fit_widths(cols: &[f32], avail: f32, spacing: f32) -> Vec<f32> {
    let last = cols.len().saturating_sub(1);
    let share = |i: usize, w: f32| if i == last || w <= 0.0 { w.max(REMAINDER_SHARE) } else { w };
    let total: f32 = cols.iter().enumerate().map(|(i, w)| share(i, *w)).sum();
    let room = (avail - spacing * cols.len() as f32).max(MIN_COL * cols.len() as f32);
    let scale = if total > 0.0 { room / total } else { 1.0 };
    cols.iter().map(|w| (w * scale).max(MIN_COL)).collect()
}

fn builder<'a>(ui: &'a mut Ui, spec: &TableSpec) -> TableBuilder<'a> {
    let avail = ui.available_width();
    let widths: Vec<f32> = spec.shown().map(|(_, c)| c.1).collect();
    let fitted = fit_widths(&widths, avail, ui.spacing().item_spacing.x);
    // The width bucket is part of the id: after a window resize the columns are fitted again,
    // while a column the user dragged keeps its width until then.
    let bucket = (avail / 24.0).round() as i32;
    let mut tb = TableBuilder::new(ui)
        .id_salt((spec.id, bucket))
        .striped(true)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center))
        .min_scrolled_height(spec.height.min(220.0))
        .max_scroll_height(spec.height);
    for (i, w) in widths.iter().enumerate() {
        tb = tb.column(if i + 1 == widths.len() || *w <= 0.0 {
            Column::remainder().at_least(MIN_COL).clip(true)
        } else {
            Column::initial(fitted[i]).at_least(MIN_COL).resizable(true).clip(true)
        });
    }
    tb
}

fn header_cell(ui: &mut Ui, name: &str, st: Option<(usize, bool)>, i: usize) -> bool {
    let arrow = match st {
        Some((c, true)) if c == i => format!(" {}", ic::CARET_UP),
        Some((c, false)) if c == i => format!(" {}", ic::CARET_DOWN),
        _ => String::new(),
    };
    let text = RichText::new(tr(format!("{}{arrow}", crate::i18n::t(name).to_uppercase())))
        .family(semibold())
        .size(10.5)
        .color(FAINT());
    let r = ui.add(egui::Label::new(tr(text)).sense(Sense::click()));
    if r.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r.clicked()
}

/// Lower-case with Turkish dotted/dotless i folded together.
pub fn fold(s: &str) -> String {
    s.to_lowercase().replace("i\u{307}", "i").replace('ı', "i")
}

/// Case-insensitive (Turkish-aware) match of `q` against any of the given fields.
pub fn matches(q: &str, fields: &[&str]) -> bool {
    if q.is_empty() {
        return true;
    }
    let q = fold(q);
    fields.iter().any(|f| fold(f).contains(&q))
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_is_case_insensitive() {
        assert!(super::matches("", &["x"]));
        assert!(super::matches("SSH", &["a", "sshd.service"]));
        assert!(super::matches("çalış", &["ÇALIŞIYOR"]));
        assert!(!super::matches("nginx", &["apache"]));
    }

    #[test]
    fn widths_fit_the_space() {
        // 200 + 100 + remainder share 180 = 480 requested; half the room halves every column.
        let cols = [200.0, 100.0, 0.0];
        let w = super::fit_widths(&cols, 240.0 + 3.0 * 8.0, 8.0);
        assert_eq!((w[0], w[1]), (100.0, 50.0));
        assert!(super::fit_widths(&cols, 3000.0, 8.0)[0] > 200.0);
        assert!(super::fit_widths(&cols, 10.0, 8.0).iter().all(|x| *x >= super::MIN_COL));
    }
}
