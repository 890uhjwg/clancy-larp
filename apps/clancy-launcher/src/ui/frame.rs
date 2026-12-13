//! The window's frame: the side bar (the mark, the pages, the supporters) and the footer (the status and PLAY).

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
        // Steps of one number (sensitivity, a budget, sharpening) are a slider.
        let steps = slider_steps(&values);
        let default_word = self.t("b_default");
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            changed = match &steps {
                Some(steps) => step_slider(ui, &values, &labels, steps, &mut cur, default_word),
                None => picker(ui, key, &values, &labels, &mut cur, 250.0),
            };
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

    /// The launcher's language, a row of the Support page.
    pub(super) fn language_row(&mut self, ui: &mut egui::Ui) {
        let mut lang_value = self.lang.code().to_owned();
        let langs: Vec<String> = Lang::ALL.iter().map(|l| l.code().to_owned()).collect();
        let names: Vec<String> = Lang::ALL.iter().map(|l| l.name().to_owned()).collect();
        let mut changed = false;
        card(ui, self.t("lang_title"), self.t("lang_tip"), true, |ui| {
            changed = picker(ui, "ui_language", &langs, &names, &mut lang_value, 220.0);
        });
        if changed {
            self.s.set("ui_language", lang_value.as_str());
            self.lang = App::lang_of(&lang_value);
            if matches!(self.lang, Lang::ZhCn | Lang::ZhTw) {
                fonts(ui.ctx(), true);
            }
            self.lang_arg = None;
        }
    }

    pub(super) fn nav(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        // The mark and the name, the version under them.
        let mark = Rect::from_min_size(pos2(rect.left() + 24.0, rect.top() + 26.0), vec2(28.0, 34.0));
        super::brand::paint_mark(ui.painter(), mark);
        let name = paint_text(ui, pos2(mark.right() + 12.0, mark.center().y - 3.0), Align2::LEFT_CENTER, "CLANCY", cond(21.0), c::TEXT);
        paint_text(ui, pos2(name.left() + 1.0, name.bottom() - 1.0), Align2::LEFT_TOP, &format!("v{}", self.root.version), small(), c::DIM);
        let top = mark.bottom() + 30.0;
        const ROW: f32 = 42.0;
        for (n, (_, key, glyph)) in PAGES.iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.left() + 14.0, top + (ROW + 4.0) * n as f32), vec2(rect.width() - 26.0, ROW));
            let resp = ui.interact(r, ui.scope_id().with(("nav", n)), Sense::click()).on_hover_text(fmt(self.t("nav_tip"), &[&format!("Ctrl+{}", n + 1)]));
            if resp.clicked() {
                self.page = n;
            }
            let sel = self.page == n;
            let p = ui.painter();
            if sel {
                p.rect_filled(r, CornerRadius::same(9), c::NAV_SEL);
            } else if resp.hovered() {
                p.rect_filled(r, CornerRadius::same(9), c::NAV_HOVER);
            }
            paint_text(ui, pos2(r.left() + 22.0, r.center().y), Align2::CENTER_CENTER, &glyph.to_string(), icon(12.0), if sel { c::ACCENT } else { c::SUB });
            let font = FontId::new(pt(11.0), eframe::egui::FontFamily::Name(if sel { "semibold" } else { "medium" }.into()));
            paint_text(ui, pos2(r.left() + 44.0, r.center().y), Align2::LEFT_CENTER, self.t(key), font, if sel || resp.hovered() { c::TEXT } else { c::NAV_TEXT });
        }
        let below = top + (ROW + 4.0) * PAGES.len() as f32 + 12.0;
        // At the bottom: the version and the update check, the support card, the supporters.
        let ver = Rect::from_min_size(pos2(rect.left() + 14.0, rect.bottom() - 16.0 - 44.0), vec2(rect.width() - 26.0, 44.0));
        let card = Rect::from_min_size(pos2(ver.left(), ver.top() - 8.0 - 52.0), vec2(ver.width(), 52.0));
        let strip = Rect::from_min_size(pos2(card.left() + 2.0, card.top() - 10.0 - 18.0), vec2(card.width() - 4.0, 18.0));
        if ver.top() >= below {
            let resp = ui.interact(ver, ui.scope_id().with("ver"), Sense::click());
            let p = ui.painter();
            p.rect_filled(ver, CornerRadius::same(10), if resp.hovered() { c::NAV_SEL } else { c::NAV_HOVER });
            paint_text(ui, pos2(ver.left() + 14.0, ver.center().y), Align2::LEFT_CENTER, &format!("v{}", self.root.version), strong(), c::TEXT);
            let (word, color) = match &self.check {
                Check::New(r) => (fmt(self.t("nav_update"), &[&r.version_text()]), c::ACCENT),
                Check::Checking(_) => (self.t("upd_checking").to_owned(), c::SUB),
                _ => (self.t("nav_check").to_owned(), c::SUB),
            };
            paint_text(ui, pos2(ver.right() - 14.0, ver.center().y), Align2::RIGHT_CENTER, &word, small(), color);
            if resp.clicked() {
                match &self.check {
                    Check::New(_) => self.on_update(),
                    Check::Checking(_) => {}
                    _ => self.start_check(),
                }
            }
        }
        if card.top() >= below {
            let resp = ui.interact(card, ui.scope_id().with("donate"), Sense::click());
            let p = ui.painter();
            p.rect_filled(card, CornerRadius::same(10), if resp.is_pointer_button_down_on() { c::ACCENT_DOWN } else if resp.hovered() { c::ACCENT_HOVER } else { c::ACCENT });
            paint_text(ui, pos2(card.left() + 22.0, card.center().y), Align2::CENTER_CENTER, "\u{EB51}", icon(13.0), c::WHITE);
            paint_text(ui, pos2(card.left() + 44.0, card.center().y - 8.0), Align2::LEFT_CENTER, self.t("nav_support"), strong(), c::WHITE);
            paint_text(ui, pos2(card.left() + 44.0, card.center().y + 9.0), Align2::LEFT_CENTER, self.t("donate"), small(), Color32::from_rgb(0xFF, 0xD9, 0xDB));
            if resp.on_hover_text(self.t("donate_tip")).clicked() {
                paths::open(paths::DONATE_URL);
            }
        }
        // The supporters' names, amounts and messages running right to left (the list the project
        // publishes; nothing when it could not be read). It opens the donation page too.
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
    }

    pub(super) fn footer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, nav_w: f32) {
        let rect = ui.max_rect();
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, c::LINE));
        // While this folder's game runs, PLAY ends it instead (after a question).
        let ending = !self.running.1.is_empty();
        let play_label = if ending { self.t("end_game") } else { self.t("play") };
        let play_w = (ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(17.0), c::TEXT).size().x) + 90.0).max(180.0);
        let play_rect = Rect::from_min_size(pos2(rect.right() - 24.0 - play_w, rect.center().y - 23.0), vec2(play_w, 46.0));
        let enabled = self.root.layer.is_some() && self.task.is_none();
        let mut clicked = false;
        let home = false;
        if !home { ui.scope_builder(egui::UiBuilder::new().max_rect(play_rect), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let (r, resp) = ui.allocate_exact_size(vec2(play_w, 46.0), Sense::click());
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
                ui.painter().rect_filled(r, CornerRadius::same(10), fill);
                if ending {
                    ui.painter().rect_stroke(r, CornerRadius::same(10), Stroke::new(1.0, c::BAD), StrokeKind::Inside);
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
        }); }
        // The Enter keycap left of PLAY.
        let kw = ui.fonts_mut(|f| f.layout_no_wrap("Enter".to_owned(), small(), c::SUB).size().x) + 16.0;
        let key = Rect::from_min_size(pos2(play_rect.left() - 12.0 - kw, rect.center().y - 11.0), vec2(kw, 22.0));
        // The status on the left: ready, or what is missing (a click shows Home's status).
        let ok = self.ok();
        let status = if ok { self.t("ready") } else { self.t("missing") };
        let sr = paint_text(ui, pos2(rect.left() + 32.0 + 16.0, rect.center().y), Align2::LEFT_CENTER, status, strong(), if ok { c::TEXT } else { c::ACCENT });
        ui.painter().circle_filled(pos2(rect.left() + 32.0 + 4.0, rect.center().y), 4.5, if ok { c::GOOD } else { c::ACCENT });
        let sresp = ui.interact(sr.expand(6.0), ui.scope_id().with("status"), Sense::click());
        if !ok && sresp.on_hover_text(self.t("missing_tip")).clicked() {
            self.page = 0;
        }
        // Prepare shaders beside PLAY, as a word with its icon, where it fits right of the status.
        let label = self.t("t_prepare");
        let lw = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), strong(), c::TEXT).size().x) + 30.0;
        let prep = Rect::from_min_size(pos2(play_rect.left() - 16.0 - lw, rect.center().y - 18.0), vec2(lw, 36.0));
        if prep.left() > sr.right() + 24.0 {
            let busy = self.preparing.is_some() || self.task.is_some();
            let resp = ui.interact(prep, ui.scope_id().with("prepare"), if busy { Sense::hover() } else { Sense::click() });
            let color = if busy { c::DIM } else if resp.hovered() { c::TEXT } else { c::SUB };
            if resp.hovered() && !busy {
                ui.painter().rect_filled(prep, CornerRadius::same(8), c::NAV_HOVER);
            }
            paint_text(ui, pos2(prep.left() + 14.0, prep.center().y), Align2::CENTER_CENTER, "\u{E7B8}", icon(10.5), color);
            paint_text(ui, pos2(prep.left() + 28.0, prep.center().y), Align2::LEFT_CENTER, label, strong(), color);
            if resp.on_hover_text(self.t("t_prepare_note")).clicked() && !busy {
                self.prepare_shaders();
            }
        }
        let _ = key;
        let _ = nav_w;
        if clicked && ending {
            self.ask(self.t("m_end_game"), Kind::Question, Then::EndOnly(self.running.1.clone()));
        } else if clicked {
            self.play(ctx, 0);
        }
    }

    // ---- pages ----

}
