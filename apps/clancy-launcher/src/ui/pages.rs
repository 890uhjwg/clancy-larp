//! The five pages the side bar shows, made of the older pages' parts: Home (the game folder,
//! the suggestion, updates and the status), Graphics (the window and the picture), Controls,
//! Game and mods (F10's options and the mods, in two tabs) and Support (logs, saves, the cache,
//! the GPU timeout, the launcher, and the advanced options behind a switch).

use super::*;

impl App {
    pub(super) fn page_home(&mut self, ui: &mut egui::Ui) {
        self.hero(ui);
        ui.add_space(18.0);
        self.page_game(ui);
    }

    /// Home's top: the mark large behind, the state, PLAY and two shortcuts, then the PC's facts.
    fn hero(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(width, 196.0), Sense::hover());
        let p = ui.painter();
        // Charcoal going into deep red from the left, the mark faded on the right.
        let mut mesh = egui::Mesh::default();
        let (left, right) = (Color32::from_rgb(0x2A, 0x0D, 0x10), c::CARD);
        mesh.colored_vertex(rect.left_top(), left);
        mesh.colored_vertex(rect.right_top(), right);
        mesh.colored_vertex(rect.right_bottom(), right);
        mesh.colored_vertex(rect.left_bottom(), left);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(egui::Shape::mesh(mesh));
        p.rect_filled(Rect::from_min_size(rect.left_top(), vec2(3.0, rect.height())), 0.0, c::ACCENT);
        let mark = Rect::from_center_size(pos2(rect.right() - 110.0, rect.center().y), vec2(150.0, 176.0));
        super::brand::paint_mark_faded(&p.with_clip_rect(rect), mark, 0.16);
        let ok = self.ok();
        let x = rect.left() + 32.0;
        let title = if ok { self.t("hero_ready") } else { self.t("hero_missing") };
        let t = paint_text(ui, pos2(x, rect.top() + 28.0), Align2::LEFT_TOP, &title.to_uppercase(), cond(26.0), c::TEXT);
        let sub = match &self.check {
            Check::New(r) => fmt(self.t("upd_banner"), &[&r.version_text()]),
            _ => fmt(self.t("hero_sub"), &[&self.root.version]),
        };
        paint_text(ui, pos2(x + 1.0, t.bottom() + 4.0), Align2::LEFT_TOP, &sub, desc(), if matches!(self.check, Check::New(_)) { c::ACCENT } else { c::SUB });
        // PLAY, and the two things done most after it.
        let row = Rect::from_min_size(pos2(x, rect.bottom() - 32.0 - 48.0), vec2(width - 64.0, 48.0));
        let mut act = "";
        ui.scope_builder(egui::UiBuilder::new().max_rect(row), |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(self.root.layer.is_some() && self.task.is_none(), |ui| {
                    if play_button(ui, self.t("play"), 200.0, 48.0).on_hover_text(self.t("play_tip")).clicked() {
                        act = "play";
                    }
                });
                ui.add_space(8.0);
                if button(ui, self.t("t_prepare"), false, 150.0, 48.0).on_hover_text(self.t("t_prepare_note")).clicked() {
                    act = "prepare";
                }
                if button(ui, self.t("t_zip"), false, 150.0, 48.0).on_hover_text(self.t("t_zip_note")).clicked() {
                    act = "zip";
                }
            });
        });
        match act {
            "play" => self.play(ui.ctx(), 0),
            "prepare" => self.prepare_shaders(),
            "zip" => self.page = PAGES.iter().position(|p| p.0 == "support").unwrap_or(0),
            _ => {}
        }
        // The PC's facts, as tags.
        ui.add_space(10.0);
        let mut facts: Vec<String> = Vec::new();
        if let Some(hw) = &self.hw {
            facts.push(hw.gpu.clone());
            facts.push(format!("{:.0} GB VRAM", hw.vram_gb));
            facts.push(format!("{:.0} GB RAM", hw.ram_gb));
            facts.push(format!("{}x{} {} Hz", hw.screen_w, hw.screen_h, hw.hz));
            if let Some(d) = &hw.driver {
                facts.push(format!("{} {}", self.t("hero_driver"), d.month_year()));
            }
        }
        facts.push(self.label_of("console", self.s.get("console")));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for f in &facts {
                egui::Frame::new().fill(c::CARD).stroke(Stroke::new(1.0, c::CARD_LINE)).inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                    ui.label(RichText::new(f).font(small()).color(c::SUB));
                });
            }
        });
    }

    pub(super) fn page_graphics(&mut self, ui: &mut egui::Ui) {
        self.page_display(ui);
        ui.add_space(12.0);
        self.page_quality(ui);
    }

    pub(super) fn page_game_mods(&mut self, ui: &mut egui::Ui) {
        let tabs = [self.t("tab_options"), self.t("tab_mods")];
        ui.horizontal(|ui| {
            for (n, label) in tabs.iter().enumerate() {
                let sel = self.game_tab == n;
                let b = egui::Button::new(RichText::new(*label).font(body()).color(if sel { c::WHITE } else { c::TEXT }))
                    .fill(if sel { c::ACCENT } else { c::FIELD })
                    .stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, c::FIELD_LINE) })
                    .corner_radius(CornerRadius::same(5))
                    .min_size(vec2(120.0, 32.0));
                if ui.add(b).clicked() {
                    self.game_tab = n;
                }
            }
        });
        ui.add_space(8.0);
        if self.game_tab == 0 {
            self.page_options(ui);
        } else {
            self.page_mods(ui);
        }
    }

    pub(super) fn page_support(&mut self, ui: &mut egui::Ui) {
        head(ui, self.t("grp_launcher_lang"), true);
        self.language_row(ui);
        ui.add_space(12.0);
        self.page_tools(ui);
        ui.add_space(12.0);
        let mut open = self.advanced_open;
        card(ui, self.t("adv_show"), self.t("adv_show_note"), true, |ui| {
            toggle(ui, &mut open, self.t("on"), self.t("off"));
        });
        self.advanced_open = open;
        if open {
            self.page_advanced(ui);
        }
    }
}

/// The pages' ids of the launcher before 1.8.5 (`last_tab` in `launcher.ini`), as the page now
/// holding each.
pub(super) fn page_of_old(id: &str) -> Option<&'static str> {
    Some(match id {
        "game" => "home",
        "display" | "quality" => "graphics",
        "controls" => "controls",
        "options" | "mods" => "game_mods",
        "advanced" | "tools" => "support",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_old_page_opens_the_page_that_holds_it_now() {
        for old in ["game", "display", "quality", "controls", "options", "advanced", "mods", "tools"] {
            let new = page_of_old(old).expect(old);
            assert!(PAGES.iter().any(|p| p.0 == new), "{old} -> {new}");
        }
        assert_eq!(page_of_old("graphics"), None);
    }

    #[test]
    fn lists_of_number_steps_become_sliders() {
        let list = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
        // A field of view: the default, then 80 to 120 in fives.
        assert_eq!(slider_steps(&list(&["default", "80", "85", "90", "95", "100"])), Some(vec![1, 2, 3, 4, 5]));
        assert_eq!(slider_steps(&list(&["0.5", "0.75", "1", "1.25"])), Some(vec![0, 1, 2, 3]));
        // Too few numbers, words among them, or out of order: a list.
        assert_eq!(slider_steps(&list(&["default", "30", "60", "120"])), None);
        assert_eq!(slider_steps(&list(&["off", "on", "1", "2", "3", "4"])), None);
        assert_eq!(slider_steps(&list(&["80", "100", "90", "110"])), None);
        assert_eq!(slider_steps(&list(&["windowed", "borderless"])), None);
    }
}
