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

use crate::theme::*;
use eframe::egui::{self, Align, Layout, RichText, Sense, Ui};
use egui_extras::{Column, TableBuilder};
use egui_phosphor::regular as ic;
use std::collections::HashMap;

/// Sort state per table id: (column, ascending).
pub type SortState = HashMap<String, (usize, bool)>;

/// Column definition: header and initial width (`0.0` = take the remaining space).
pub type Col<'a> = (&'a str, f32);

pub struct TableSpec<'a> {
    pub id: &'a str,
    pub cols: &'a [Col<'a>],
    pub height: f32,
    pub row_h: f32,
}

impl<'a> TableSpec<'a> {
    pub fn new(id: &'a str, cols: &'a [Col<'a>], height: f32) -> Self {
        TableSpec { id, cols, height, row_h: 28.0 }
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
        for (i, (name, _)) in spec.cols.iter().enumerate() {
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
            for c in 0..spec.cols.len() {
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

fn builder<'a>(ui: &'a mut Ui, spec: &TableSpec) -> TableBuilder<'a> {
    let mut tb = TableBuilder::new(ui)
        .id_salt(spec.id)
        .striped(true)
        .sense(Sense::click())
        .cell_layout(Layout::left_to_right(Align::Center))
        .min_scrolled_height(spec.height.min(220.0))
        .max_scroll_height(spec.height);
    let last = spec.cols.len() - 1;
    for (i, (_, w)) in spec.cols.iter().enumerate() {
        tb = tb.column(if i == last || *w <= 0.0 {
            Column::remainder().clip(true)
        } else {
            Column::initial(*w).at_least(40.0).resizable(true).clip(true)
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
    let text =
        RichText::new(format!("{}{arrow}", name.to_uppercase())).family(semibold()).size(10.5).color(FAINT);
    let r = ui.add(egui::Label::new(text).sense(Sense::click()));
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
}
