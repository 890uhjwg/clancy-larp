//! The controls every page draws with: headings, cards, switches, lists, buttons, bars.

use super::*;

/// A time taken as minutes and seconds (`3:07`).
pub(super) fn clock(d: std::time::Duration) -> String {
    let s = d.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}

pub(super) fn paint_text(ui: &egui::Ui, pos: egui::Pos2, anchor: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos, anchor, s, font, color)
}

/// A section heading (upper case, dim).
pub(super) fn head(ui: &mut egui::Ui, s: &str, first: bool) {
    if !first {
        ui.add_space(22.0);
    }
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(3.0, 14.0), Sense::hover());
        ui.painter().rect_filled(r, 0.0, c::ACCENT);
        ui.add_space(4.0);
        ui.label(RichText::new(s.to_uppercase()).font(cond(12.5)).color(c::SUB));
    });
    ui.add_space(6.0);
}

/// A card: the title and its note on the left, the control on the right.
pub(super) fn card(ui: &mut egui::Ui, title: &str, note: &str, enabled: bool, control: impl FnOnce(&mut egui::Ui)) {
    // Rows of a section touch, a hairline of the page between them: one block of rows.
    egui::Frame::new()
        .fill(c::CARD)
        .corner_radius(CornerRadius::ZERO)
        .inner_margin(egui::Margin::symmetric(18, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Sides::new().shrink_left().spacing(24.0).show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).font(title_font()).color(if enabled { c::TEXT } else { c::DIM }));
                        if !note.is_empty() {
                            ui.add(egui::Label::new(RichText::new(note).font(desc()).color(c::SUB)).wrap());
                        }
                    });
                },
                |ui| {
                    ui.add_enabled_ui(enabled, control);
                },
            );
        });
    ui.add_space(1.0);
}

/// An on/off switch (42 x 22) with "On"/"Off" beside it; true when it changed.
pub(super) fn toggle(ui: &mut egui::Ui, value: &mut bool, on: &str, off: &str) -> bool {
    let enabled = ui.is_enabled();
    let word = if *value { on } else { off };
    let word_w = ui.fonts_mut(|f| f.layout_no_wrap(on.to_owned(), body(), c::TEXT).size().x.max(f.layout_no_wrap(off.to_owned(), body(), c::TEXT).size().x));
    let (rect, resp) = ui.allocate_exact_size(vec2(44.0 + 12.0 + word_w + 4.0, 30.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *value = !*value;
        changed = true;
    }
    let sw = Rect::from_min_size(pos2(rect.right() - 3.0 - 42.0, rect.center().y - 11.0), vec2(42.0, 22.0));
    let hover = resp.hovered();
    let p = ui.painter();
    if !enabled {
        p.rect_filled(sw, CornerRadius::same(11), c::FIELD_OFF);
        p.rect_stroke(sw, CornerRadius::same(11), Stroke::new(1.5, c::CARD_LINE), StrokeKind::Inside);
    } else if *value {
        p.rect_filled(sw, CornerRadius::same(11), if hover { c::ACCENT_HOVER } else { c::ACCENT });
    } else {
        p.rect_stroke(sw, CornerRadius::same(11), Stroke::new(1.5, if hover { c::TEXT } else { c::SUB }), StrokeKind::Inside);
    }
    let d = 12.0;
    let x = if *value { sw.right() - 5.0 - d } else { sw.left() + 5.0 };
    let knob = if !enabled {
        c::DIM
    } else if *value {
        c::WHITE
    } else if hover {
        c::TEXT
    } else {
        c::SUB
    };
    p.circle_filled(pos2(x + d / 2.0, sw.center().y), d / 2.0, knob);
    let color = if !enabled {
        c::DIM
    } else if *value {
        c::TEXT
    } else {
        c::SUB
    };
    paint_text(ui, pos2(sw.left() - 12.0, rect.center().y), Align2::RIGHT_CENTER, word, body(), color);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.shrink(1.0), CornerRadius::same(4), Stroke::new(1.0, c::FOCUS), StrokeKind::Inside);
    }
    changed
}

/// The places in `values` of a list that reads as steps of one number: at least four values
/// that are numbers, in order, and at most one that is not (the default, at either end).
/// `None` for any other list (it stays a list of choices).
pub(super) fn slider_steps(values: &[String]) -> Option<Vec<usize>> {
    let numbers: Vec<(usize, f64)> = values.iter().enumerate().filter_map(|(i, v)| v.trim().parse::<f64>().ok().map(|n| (i, n))).collect();
    let others = values.len() - numbers.len();
    if numbers.len() < 4 || others > 1 {
        return None;
    }
    let ascending = numbers.windows(2).all(|w| w[0].1 < w[1].1);
    let descending = numbers.windows(2).all(|w| w[0].1 > w[1].1);
    (ascending || descending).then(|| numbers.into_iter().map(|(i, _)| i).collect())
}

/// A slider over the steps `steps` of `values` (from [`slider_steps`]) with the step's label
/// beside it, and a Default button where the list has a value that is no number; true when
/// `current` changed.
pub(super) fn step_slider(ui: &mut egui::Ui, values: &[String], labels: &[String], steps: &[usize], current: &mut String, default_word: &str) -> bool {
    let default = values.iter().position(|v| v.trim().parse::<f64>().is_err());
    let at = steps.iter().position(|&i| values[i] == *current);
    let mut changed = false;
    // The row's right side runs right to left: the value, the slider, then Default.
    ui.horizontal(|ui| {
        let label = at.map_or_else(|| "\u{2014}".to_owned(), |a| labels[steps[a]].clone());
        ui.add_sized(vec2(64.0, 30.0), egui::Label::new(RichText::new(label).font(strong()).color(if at.is_some() { c::TEXT } else { c::SUB })));
        let mut idx = at.unwrap_or(steps.len() / 2);
        let r = ui.add_sized(
            vec2(200.0, 30.0),
            egui::Slider::new(&mut idx, 0..=steps.len() - 1).show_value(false).handle_shape(egui::style::HandleShape::Rect { aspect_ratio: 0.6 }).trailing_fill(at.is_some()),
        );
        if r.changed() && values[steps[idx]] != *current {
            *current = values[steps[idx]].clone();
            changed = true;
        }
        if let Some(d) = default {
            let on = at.is_none();
            let b = egui::Button::new(RichText::new(default_word).font(small()).color(if on { c::TEXT } else { c::SUB }))
                .fill(c::FIELD)
                .stroke(Stroke::new(1.0, if on { c::ACCENT } else { c::FIELD_LINE }))
                .corner_radius(CornerRadius::same(2))
                .min_size(vec2(64.0, 26.0));
            if ui.add(b).clicked() && !on {
                *current = values[d].clone();
                changed = true;
            }
        }
    });
    changed
}

/// A list of choices (250 wide); true when it changed.
pub(super) fn picker(ui: &mut egui::Ui, id: &str, values: &[String], labels: &[String], current: &mut String, width: f32) -> bool {
    let index = values.iter().position(|v| v == current).unwrap_or(0);
    let shown = labels.get(index).cloned().unwrap_or_default();
    let mut picked = index;
    egui::ComboBox::from_id_salt(id).width(width).height(400.0).selected_text(RichText::new(shown).font(body())).show_ui(ui, |ui| {
        for (i, l) in labels.iter().enumerate() {
            ui.selectable_value(&mut picked, i, RichText::new(l).font(body()));
        }
    });
    if (picked != index || values.get(index) != Some(current)) && picked < values.len() {
        *current = values[picked].clone();
        return true;
    }
    false
}

/// A button: the accent's (`primary`) or the fields' colours.
pub(super) fn button(ui: &mut egui::Ui, s: &str, primary: bool, min_width: f32, height: f32) -> egui::Response {
    let enabled = ui.is_enabled();
    let (fill, stroke, color) = if primary {
        (if enabled { c::ACCENT } else { c::OFF }, Stroke::NONE, if enabled { c::WHITE } else { c::DIM })
    } else {
        (if enabled { c::FIELD } else { c::FIELD_OFF }, Stroke::new(1.0, c::FIELD_LINE), if enabled { c::TEXT } else { c::DIM })
    };
    let b = egui::Button::new(RichText::new(s).color(color).font(if primary { cond(17.0) } else { body() }))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(2))
        .min_size(vec2(min_width, height));
    let r = ui.add(b);
    if primary && enabled && r.hovered() {
        ui.painter().rect_filled(r.rect, CornerRadius::same(2), Color32::from_white_alpha(14));
    }
    r
}

/// The big PLAY button: a triangle drawn before the word (the condensed font has no such
/// glyph), `width` by `height`, signal red.
pub(super) fn play_button(ui: &mut egui::Ui, label: &str, width: f32, height: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let on = ui.is_enabled();
    let fill = if !on {
        c::OFF
    } else if resp.is_pointer_button_down_on() {
        c::ACCENT_DOWN
    } else if resp.hovered() {
        c::ACCENT_HOVER
    } else {
        c::ACCENT
    };
    ui.painter().rect_filled(r, CornerRadius::same(2), fill);
    let font = cond(18.0);
    let tw = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font.clone(), c::TEXT).size().x);
    let left = r.center().x - (13.0 + 12.0 + tw) / 2.0;
    let cy = r.center().y;
    let h = 13.0 * 0.58;
    let color = if on { c::WHITE } else { c::DIM };
    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(left, cy - h), pos2(left + 13.0, cy), pos2(left, cy + h)], color, Stroke::NONE));
    paint_text(ui, pos2(left + 25.0, cy), Align2::LEFT_CENTER, label, font, color);
    resp
}

/// An information bar (`warn`: the warning's colour and glyph).
pub(super) fn banner(ui: &mut egui::Ui, s: &str, warn: bool) {
    egui::Frame::new().fill(c::CARD).corner_radius(CornerRadius::ZERO).inner_margin(egui::Margin { left: 44, right: 16, top: 11, bottom: 11 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(s).font(desc()).color(c::BANNER_TEXT)).wrap());
        let r = ui.min_rect();
        let outer = r.expand2(vec2(0.0, 11.0));
        let left = outer.left() - 44.0;
        ui.painter().rect_filled(Rect::from_min_size(pos2(left, outer.top()), vec2(3.0, outer.height())), 0.0, if warn { c::WARN } else { c::ACCENT_DOWN });
        paint_text(ui, pos2(left + 24.0, outer.center().y), Align2::CENTER_CENTER, if warn { "\u{E7BA}" } else { "\u{E946}" }, icon(11.0), if warn { c::WARN } else { c::SUB });
    });
    ui.add_space(6.0);
}
