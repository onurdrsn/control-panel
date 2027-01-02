/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/gui/src/widgets/chart.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Charts: stacked activity histogram over the report window and   */
/*            live line charts.                                               */
/*                                                                            */
/* ************************************************************************** */

//! Charts: stacked activity histogram over the report window and live line charts.

use crate::theme::*;
use eframe::egui::{Color32, Ui};
use egui_plot::{Bar, BarChart, Corner, HoverPosition, Legend, Line, Plot, PlotPoints};

/// One stacked series: name, color, event timestamps (unix seconds).
pub type Series<'a> = (&'a str, Color32, Vec<i64>);

/// Bin size for a window: 1 h up to 1.5 days, then 3 h, 6 h, 1 day.
pub fn bin_for(span: i64) -> i64 {
    match span {
        s if s <= 36 * 3600 => 3600,
        s if s <= 4 * 86400 => 3 * 3600,
        s if s <= 8 * 86400 => 6 * 3600,
        _ => 86400,
    }
}

/// Count events into `n` bins starting at `since`.
pub fn histogram(events: &[i64], since: i64, bin: i64, n: usize) -> Vec<f64> {
    let mut c = vec![0f64; n];
    for e in events {
        let i = ((e - since).max(0) / bin) as usize;
        if i < n {
            c[i] += 1.0;
        }
    }
    c
}

fn bin_label(since: i64, bin: i64, span: i64, x: f64) -> String {
    let t = since + (x.round() as i64) * bin;
    chrono::DateTime::from_timestamp(t, 0)
        .map(|d| {
            let d = d.with_timezone(&chrono::Local);
            let f = if bin >= 86400 {
                "%d.%m"
            } else if span > 36 * 3600 {
                "%d.%m %H:00"
            } else {
                "%H:00"
            };
            d.format(f).to_string()
        })
        .unwrap_or_default()
}

/// Stacked bar chart of events per time bin.
pub fn activity_chart(ui: &mut Ui, id: &str, since: i64, until: i64, series: Vec<Series>, height: f32) {
    let span = (until - since).max(3600);
    let bin = bin_for(span);
    let n = ((span + bin - 1) / bin) as usize;
    let mut charts: Vec<BarChart> = Vec::new();
    for (name, col, ev) in series {
        let bars: Vec<Bar> = histogram(&ev, since, bin, n)
            .iter()
            .enumerate()
            .map(|(i, v)| Bar::new(i as f64, *v).width(0.72))
            .collect();
        let mut ch = BarChart::new(crate::i18n::t(name), bars).color(col);
        if !charts.is_empty() {
            let refs: Vec<&BarChart> = charts.iter().collect();
            ch = ch.stack_on(&refs);
        }
        charts.push(ch);
    }
    base_plot(id, height)
        .show_grid([false, true])
        .x_axis_formatter(move |m, _| {
            if m.value.fract().abs() < 1e-6 && m.value >= 0.0 {
                bin_label(since, bin, span, m.value)
            } else {
                String::new()
            }
        })
        .label_formatter(move |p| {
            let (name, pos) = match p {
                HoverPosition::NearDataPoint { plot_name, position, .. } => {
                    (plot_name.to_string(), *position)
                }
                HoverPosition::Elsewhere { position } => (String::new(), *position),
            };
            Some(format!("{name}\n{} · {:.0}", bin_label(since, bin, span, pos.x), pos.y))
        })
        .show(ui, |pu| charts.into_iter().for_each(|c| pu.bar_chart(c)));
}

fn base_plot(id: &str, height: f32) -> Plot<'static> {
    Plot::new(id.to_string())
        .height(height)
        .legend(Legend::default().position(Corner::LeftTop))
        .allow_zoom(false)
        .allow_drag(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .y_axis_min_width(34.0)
        .include_y(0.0)
}

/// Live line chart: each series is (name, color, points [seconds, value]).
pub fn line_chart(
    ui: &mut Ui,
    id: &str,
    unit: &'static str,
    series: Vec<(&str, Color32, Vec<[f64; 2]>)>,
    height: f32,
) {
    base_plot(id, height)
        .x_axis_formatter(|m, _| crate::i18n::t(&format!("{:.0} sn", m.value)))
        .y_axis_formatter(move |m, _| format!("{:.0}{unit}", m.value))
        .show(ui, |pu| {
            for (name, col, pts) in series {
                pu.line(
                    Line::new(crate::i18n::t(name), PlotPoints::from(pts))
                        .color(col)
                        .width(2.0)
                        .fill(0.0)
                        .fill_alpha(0.08),
                );
            }
        });
    let _ = DIM();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bins_scale_with_window() {
        assert_eq!(bin_for(3600), 3600);
        assert_eq!(bin_for(3 * 86400), 3 * 3600);
        assert_eq!(bin_for(30 * 86400), 86400);
    }

    #[test]
    fn histogram_counts_and_clamps() {
        let h = histogram(&[0, 10, 3600, 7300, 99_999, -5], 0, 3600, 3);
        assert_eq!(h, vec![3.0, 1.0, 1.0]);
    }
}
