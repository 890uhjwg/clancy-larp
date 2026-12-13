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
        ui.add_space(12.0);
    }
    ui.add_space(4.0);
    ui.label(RichText::new(s.to_uppercase()).font(cond(11.5)).color(c::SUB));
    ui.add_space(2.0);
}

/// A card: the title and its note on the left, the control on the right.
pub(super) fn card(ui: &mut egui::Ui, title: &str, note: &str, enabled: bool, control: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(c::CARD)
        .stroke(Stroke::new(1.0, c::CARD_LINE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(16, 10))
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
    ui.add_space(4.0);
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
        .corner_radius(CornerRadius::same(if primary { 6 } else { 5 }))
        .min_size(vec2(min_width, height));
    let r = ui.add(b);
    if primary && enabled && r.hovered() {
        ui.painter().rect_filled(r.rect, CornerRadius::same(6), Color32::from_white_alpha(14));
    }
    r
}

/// An information bar (`warn`: the warning's colour and glyph).
pub(super) fn banner(ui: &mut egui::Ui, s: &str, warn: bool) {
    egui::Frame::new().fill(c::CARD).corner_radius(CornerRadius::same(6)).inner_margin(egui::Margin { left: 44, right: 16, top: 11, bottom: 11 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(s).font(desc()).color(c::BANNER_TEXT)).wrap());
        let r = ui.min_rect();
        let outer = r.expand2(vec2(0.0, 11.0));
        let left = outer.left() - 44.0;
        ui.painter().rect_filled(Rect::from_min_size(pos2(left, outer.top() + 6.0), vec2(3.0, outer.height() - 12.0)), 1.0, if warn { c::WARN } else { c::SUB });
        paint_text(ui, pos2(left + 24.0, outer.center().y), Align2::CENTER_CENTER, if warn { "\u{E7BA}" } else { "\u{E946}" }, icon(11.0), if warn { c::WARN } else { c::SUB });
    });
    ui.add_space(4.0);
}
