//! The five pages the side bar shows, made of the older pages' parts: Home (the game folder,
//! the suggestion, updates and the status), Graphics (the window and the picture), Controls,
//! Game and mods (F10's options and the mods, in two tabs) and Support (logs, saves, the cache,
//! the GPU timeout, the launcher, and the advanced options behind a switch).

use super::*;

impl App {
    pub(super) fn page_home(&mut self, ui: &mut egui::Ui) {
        self.facts(ui);
        self.page_game(ui);
    }

    /// The PC's facts, a line of them each behind a dot.
    fn facts(&mut self, ui: &mut egui::Ui) {
        let mut facts: Vec<(Color32, String)> = Vec::new();
        if let Some(hw) = &self.hw {
            facts.push((c::GOOD, format!("{}  \u{00B7}  {:.0} GB", hw.gpu, hw.vram_gb)));
            facts.push((c::GOOD, format!("{:.0} GB RAM", hw.ram_gb)));
            facts.push((c::SUB, format!("{}x{}  {} Hz", hw.screen_w, hw.screen_h, hw.hz)));
            if let Some(d) = &hw.driver {
                let old = d.age_days() > system::DRIVER_OLD_DAYS;
                facts.push((if old { c::WARN } else { c::GOOD }, format!("{} {}", self.t("hero_driver"), d.month_year())));
            }
        }
        facts.push((c::SUB, self.label_of("console", self.s.get("console"))));
        // One wrapping line: each fact a coloured dot and its words, kept together.
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = ui.available_width();
        for (n, (dot, f)) in facts.iter().enumerate() {
            let gap = if n == 0 { "" } else { "      " };
            job.append(&format!("{gap}\u{25CF} "), 0.0, egui::TextFormat { font_id: small(), color: *dot, ..Default::default() });
            job.append(&f.replace(' ', "\u{00A0}"), 0.0, egui::TextFormat { font_id: small(), color: c::SUB, ..Default::default() });
        }
        ui.label(job);
        ui.add_space(10.0);
    }

    pub(super) fn page_graphics(&mut self, ui: &mut egui::Ui) {
        self.page_display(ui);
        ui.add_space(12.0);
        self.page_quality(ui);
    }

    pub(super) fn page_game_mods(&mut self, ui: &mut egui::Ui) {
        let tabs = [self.t("tab_options"), self.t("tab_mods")];
        if let Some(n) = text_tabs(ui, &tabs, self.game_tab) {
            self.game_tab = n;
        }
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
