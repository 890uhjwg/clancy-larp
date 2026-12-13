//! The window's frame: its header, the pages' bar on the left and the footer with PLAY.

use super::*;

impl App {
    pub(super) fn toggle_card(&mut self, ui: &mut egui::Ui, key: &str, title: &str, note: &str, enabled: bool) {
        let (on, off) = (self.t("on"), self.t("off"));
        let mut v = self.s.on(key);
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            if toggle(ui, &mut v, on, off) {}
        });
        self.s.set(key, if v { "on" } else { "off" });
    }

    pub(super) fn picker_card(&mut self, ui: &mut egui::Ui, key: &str, title: &str, note: &str, enabled: bool) -> bool {
        let (values, labels) = self.choices(key);
        let mut cur = self.s.get(key).to_owned();
        let mut changed = false;
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            changed = picker(ui, key, &values, &labels, &mut cur, 250.0);
        });
        if changed || !values.contains(&cur) {
            // An unknown value (an older one, a DLSS choice on another card) is the first.
            if !values.contains(&cur) && !values.is_empty() {
                cur = values[0].clone();
            }
            self.s.set(key, cur);
        }
        changed
    }

    pub(super) fn header(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        // The mark, then the name beside it.
        let mark = Rect::from_min_size(pos2(rect.left() + 18.0, rect.top() + 11.0), vec2(34.0, 40.0));
        super::brand::paint_mark(ui.painter(), mark);
        let brand = paint_text(ui, pos2(mark.right() + 12.0, rect.top() + 10.0), Align2::LEFT_TOP, "CLANCY", cond(25.0), c::TEXT);
        let (sub, color) = match &self.check {
            Check::New(r) => (format!("v{}  ·  {}", self.root.version, fmt(self.t("upd_banner"), &[&r.version_text()])), c::ACCENT),
            _ => (format!("v{}  ·  {}", self.root.version, self.t("subtitle")), c::SUB),
        };
        paint_text(ui, pos2(brand.left() + 3.0, brand.bottom() - 4.0), Align2::LEFT_TOP, &sub, desc(), color);
        // The language, then the status pill to its left.
        let mut lang_value = self.lang.code().to_owned();
        let langs: Vec<String> = Lang::ALL.iter().map(|l| l.code().to_owned()).collect();
        let names: Vec<String> = Lang::ALL.iter().map(|l| l.name().to_owned()).collect();
        let lang_rect = Rect::from_min_size(pos2(rect.right() - 24.0 - 150.0, rect.center().y - 16.0), vec2(150.0, 32.0));
        let mut changed = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(lang_rect), |ui| {
            changed = picker(ui, "ui_language", &langs, &names, &mut lang_value, 140.0);
        })
        .response
        .on_hover_text(self.t("lang_tip"));
        if changed {
            self.s.set("ui_language", lang_value.as_str());
            self.lang = App::lang_of(&lang_value);
            if matches!(self.lang, Lang::ZhCn | Lang::ZhTw) {
                fonts(ui.ctx(), true);
            }
            self.lang_arg = None;
        }
        let ok = self.ok();
        let label = if ok { self.t("ready") } else { self.t("missing") };
        let w = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), strong(), c::TEXT).size().x) + 44.0;
        let pill = Rect::from_min_size(pos2(lang_rect.left() - 12.0 - w, rect.center().y - 14.0), vec2(w, 28.0));
        let resp = ui.interact(pill, ui.scope_id().with("pill"), if ok { Sense::hover() } else { Sense::click() });
        let p = ui.painter();
        if ok {
            p.rect_filled(pill, CornerRadius::same(14), c::CARD);
            p.rect_stroke(pill, CornerRadius::same(14), Stroke::new(1.0, c::CARD_LINE), StrokeKind::Inside);
            p.circle_filled(pos2(pill.left() + 17.0, pill.center().y), 4.0, c::GOOD);
            paint_text(ui, pos2(pill.left() + 28.0, pill.center().y), Align2::LEFT_CENTER, label, strong(), c::TEXT);
        } else {
            p.rect_filled(pill, CornerRadius::same(14), if resp.hovered() { c::ACCENT_HOVER } else { c::ACCENT });
            p.circle_filled(pos2(pill.left() + 17.0, pill.center().y), 4.0, c::WHITE);
            paint_text(ui, pos2(pill.left() + 28.0, pill.center().y), Align2::LEFT_CENTER, label, strong(), c::WHITE);
            if resp.on_hover_text(self.t("missing_tip")).clicked() {
                self.page = 0;
            }
        }
    }

    pub(super) fn nav(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        ui.painter().vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, c::LINE));
        for (n, (_, key, glyph)) in PAGES.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.left(), rect.top() + 14.0 + 48.0 * n as f32), vec2(rect.width() - 1.0, 46.0));
            let resp = ui.interact(r, ui.scope_id().with(("nav", n)), Sense::click()).on_hover_text(fmt(self.t("nav_tip"), &[&format!("Ctrl+{}", n + 1)]));
            if resp.clicked() {
                self.page = n;
            }
            let sel = self.page == n;
            let p = ui.painter();
            p.rect_filled(r, 0.0, if sel { c::NAV_SEL } else if resp.hovered() { c::NAV_HOVER } else { c::SIDE });
            if sel {
                p.rect_filled(Rect::from_min_size(pos2(r.left(), r.top() + 8.0), vec2(3.0, r.height() - 16.0)), 0.0, c::ACCENT);
            }
            paint_text(ui, pos2(r.left() + 32.0, r.center().y), Align2::CENTER_CENTER, &glyph.to_string(), icon(13.0), if sel { c::TEXT } else { c::SUB });
            paint_text(ui, pos2(r.left() + 56.0, r.center().y), Align2::LEFT_CENTER, self.t(key), head_font(11.5), if sel || resp.hovered() { c::TEXT } else { c::NAV_TEXT });
            paint_text(ui, pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, &format!("Ctrl+{}", n + 1), small(), c::NAV_HINT);
        }
        // The donation link at the bottom of the side bar, on every page: opens the page, nothing
        // more. Left out where the window is too short for it below the pages.
        let below = rect.top() + 14.0 + 48.0 * PAGES.len() as f32 + 12.0;
        let r = Rect::from_min_size(pos2(rect.left() + 16.0, rect.bottom() - 16.0 - 36.0), vec2(rect.width() - 33.0, 36.0));
        // Above it, the supporters' names, amounts and messages running right to left (the list
        // the project publishes; nothing when it could not be read). It opens the page too.
        let strip = Rect::from_min_size(pos2(r.left(), r.top() - 8.0 - 20.0), vec2(r.width(), 20.0));
        if !self.donors.0.is_empty() && strip.top() >= below {
            let resp = ui.interact(strip, ui.scope_id().with("donors"), Sense::click());
            let text = format!("{}          ", self.donors.0);
            let galley = ui.fonts_mut(|f| f.layout_no_wrap(text, small(), if resp.hovered() { c::TEXT } else { c::NAV_TEXT }));
            let width = galley.size().x.max(1.0);
            // About 30 points a second; still while the pointer rests on it, so it can be read.
            let t = ui.ctx().input(|i| i.time) as f32;
            let shift = if resp.hovered() { 0.0 } else { (t * 30.0) % width };
            let p = ui.painter().with_clip_rect(strip);
            let y = strip.center().y - galley.size().y / 2.0;
            p.galley(pos2(strip.left() - shift, y), galley.clone(), c::NAV_TEXT);
            p.galley(pos2(strip.left() - shift + width, y), galley, c::NAV_TEXT);
            if resp.on_hover_text(self.t("donors_tip")).clicked() {
                paths::open(paths::DONATE_URL);
            }
            if ui.ctx().input(|i| i.focused) {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
        }
        if r.top() >= below {
            let resp = ui.interact(r, ui.scope_id().with("donate"), Sense::click());
            let p = ui.painter();
            p.rect_filled(r, CornerRadius::same(6), if resp.is_pointer_button_down_on() { c::FIELD_DOWN } else if resp.hovered() { c::FIELD_HOVER } else { c::CARD });
            p.rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, if resp.hovered() { c::FIELD_LINE } else { c::CARD_LINE }), StrokeKind::Inside);
            let label = self.t("donate");
            let fits = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), body(), c::TEXT).size().x) <= r.width() - 16.0;
            paint_text(ui, r.center(), Align2::CENTER_CENTER, label, if fits { body() } else { small() }, if resp.hovered() { c::TEXT } else { c::NAV_TEXT });
            if resp.on_hover_text(self.t("donate_tip")).clicked() {
                paths::open(paths::DONATE_URL);
            }
        }
    }

    pub(super) fn footer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, nav_w: f32) {
        let rect = ui.max_rect();
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, c::LINE));
        // While this folder's game runs, PLAY ends it instead (after a question).
        let ending = !self.running.1.is_empty();
        let play_label = if ending { self.t("end_game") } else { self.t("play") };
        let play_w = (ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(17.0), c::TEXT).size().x) + 90.0).max(210.0);
        let play_rect = Rect::from_min_size(pos2(rect.right() - 24.0 - play_w, rect.center().y - 24.0), vec2(play_w, 48.0));
        let enabled = self.root.layer.is_some() && self.task.is_none();
        let mut clicked = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(play_rect), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let (r, resp) = ui.allocate_exact_size(vec2(play_w, 48.0), Sense::click());
                let on = ui.is_enabled();
                let fill = if !on {
                    c::OFF
                } else if ending {
                    if resp.is_pointer_button_down_on() {
                        c::FIELD_DOWN
                    } else if resp.hovered() {
                        c::FIELD_HOVER
                    } else {
                        c::FIELD
                    }
                } else if resp.is_pointer_button_down_on() {
                    c::ACCENT_DOWN
                } else if resp.hovered() {
                    c::ACCENT_HOVER
                } else {
                    c::ACCENT
                };
                ui.painter().rect_filled(r, CornerRadius::same(6), fill);
                if ending {
                    ui.painter().rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, c::BAD), StrokeKind::Inside);
                }
                if resp.has_focus() {
                    ui.painter().rect_stroke(r.shrink(3.0), CornerRadius::same(4), Stroke::new(1.5, c::WHITE), StrokeKind::Inside);
                }
                let tw = ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(17.0), c::TEXT).size().x);
                let left = r.center().x - (13.0 + 12.0 + tw) / 2.0;
                let cy = r.center().y;
                let h = 13.0 * 0.58;
                let color = if on { c::WHITE } else { c::DIM };
                if ending {
                    // A stop square in place of the play triangle.
                    ui.painter().rect_filled(Rect::from_center_size(pos2(left + 6.5, cy), vec2(12.0, 12.0)), CornerRadius::same(1), c::BAD);
                } else {
                    ui.painter().add(egui::Shape::convex_polygon(vec![pos2(left, cy - h), pos2(left + 13.0, cy), pos2(left, cy + h)], color, Stroke::NONE));
                }
                paint_text(ui, pos2(left + 25.0, cy), Align2::LEFT_CENTER, play_label, cond(17.0), color);
                let r = resp;
                clicked = r.on_hover_text(self.t(if ending { "end_game_tip" } else { "play_tip" })).clicked();
            });
        });
        // The Enter keycap left of PLAY.
        let kw = ui.fonts_mut(|f| f.layout_no_wrap("Enter".to_owned(), small(), c::SUB).size().x) + 16.0;
        let key = Rect::from_min_size(pos2(play_rect.left() - 12.0 - kw, rect.center().y - 11.0), vec2(kw, 22.0));
        let mut close = self.s.on("close_on_play");
        let cap = self.t("close_on_play");
        let toggle_x = rect.left() + nav_w + 24.0;
        let cap_w = ui.fonts_mut(|f| f.layout_no_wrap(cap.to_owned(), body(), c::TEXT).size().x);
        let collides = toggle_x + 44.0 + 12.0 + cap_w + 12.0 > key.left();
        if !collides {
            let p = ui.painter();
            p.rect_stroke(key, CornerRadius::same(4), Stroke::new(1.0, c::KEYCAP), StrokeKind::Inside);
            paint_text(ui, key.center(), Align2::CENTER_CENTER, "Enter", small(), c::SUB);
        }
        let tx = if collides { rect.left() + 20.0 } else { toggle_x };
        let tr = Rect::from_min_size(pos2(tx, rect.center().y - 15.0), vec2(44.0 + 12.0 + cap_w + 4.0, 30.0));
        let resp = ui.interact(tr, ui.scope_id().with("close_on_play"), Sense::click());
        if resp.clicked() {
            close = !close;
        }
        let sw = Rect::from_min_size(pos2(tr.left() + 3.0, tr.center().y - 11.0), vec2(42.0, 22.0));
        let p = ui.painter();
        if close {
            p.rect_filled(sw, CornerRadius::same(11), if resp.hovered() { c::ACCENT_HOVER } else { c::ACCENT });
            p.circle_filled(pos2(sw.right() - 11.0, sw.center().y), 6.0, c::WHITE);
        } else {
            p.rect_stroke(sw, CornerRadius::same(11), Stroke::new(1.5, if resp.hovered() { c::TEXT } else { c::SUB }), StrokeKind::Inside);
            p.circle_filled(pos2(sw.left() + 11.0, sw.center().y), 6.0, if resp.hovered() { c::TEXT } else { c::SUB });
        }
        paint_text(ui, pos2(sw.right() + 12.0, tr.center().y), Align2::LEFT_CENTER, cap, body(), c::TEXT);
        self.s.set("close_on_play", if close { "on" } else { "off" });
        if clicked && ending {
            self.ask(self.t("m_end_game"), Kind::Question, Then::EndOnly(self.running.1.clone()));
        } else if clicked {
            self.play(ctx, 0);
        }
    }

    // ---- pages ----

}
