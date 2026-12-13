//! The five pages the side bar shows, made of the older pages' parts: Home (the game folder,
//! the suggestion, updates and the status), Graphics (the window and the picture), Controls,
//! Game and mods (F10's options and the mods, in two tabs) and Support (logs, saves, the cache,
//! the GPU timeout, the launcher, and the advanced options behind a switch).

use super::*;

impl App {
    pub(super) fn page_home(&mut self, ui: &mut egui::Ui) {
        self.page_game(ui);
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
}
