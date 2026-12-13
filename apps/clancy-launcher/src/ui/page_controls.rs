//! The Controls page.

use super::*;

impl App {
    pub(super) fn page_controls(&mut self, ui: &mut egui::Ui) {
        head(ui, self.t("grp_input"), true);
        let was = self.s.on("native_keys");
        self.toggle_card(ui, "native_keys", "native_keys", "native_keys_note", self.task.is_none() && self.ok());
        if was != self.s.on("native_keys") && self.task.is_none() {
            self.keys_tried = true;
            self.start_task(Work::NativeKeys(self.s.on("native_keys")));
        }
        ui.horizontal(|ui| {
            ui.add_space(2.0);
            ui.hyperlink_to(RichText::new(format!("truekeys {} (GPL-3.0)", nativekeys::VERSION)).font(small()).color(c::SUB), nativekeys::PAGE);
        });
        if let Some(task) = &self.task
            && let Work::NativeKeys(_) = task.work
        {
            let p = task.progress.lock().map(|p| p.clone()).unwrap_or_default();
            banner(ui, &format!("… {p}"), false);
        }
        let native = play::native_keys_active(&self.s);
        self.picker_card(ui, "input", "input", if native { "input_native" } else { "input_note" }, !native);
        self.toggle_card(ui, "first_person", "first_person", "first_person_note", true);
        head(ui, self.t("grp_mouse"), false);
        self.picker_card(ui, "mouse_sens", "sens", "", true);
        self.toggle_card(ui, "invert_y", "invert", "invert_note", true);
        head(ui, self.t("grp_pad"), false);
        // Under SDL the DualSense's trigger effects and light bar are not sent: the switch is off there.
        let sdl = self.s.on("sdl_pads");
        self.toggle_card(ui, "ds_triggers", "triggers", if sdl { "triggers_sdl" } else { "triggers_note" }, !sdl);
        let was = self.s.on("sdl_pads");
        self.toggle_card(ui, "sdl_pads", "sdl", "sdl_note", true);
        // Turned on with SDL3 not here: fetched at once (as the status row's Get would).
        if !was && self.s.on("sdl_pads") && !play::has_sdl(self.root.layer.as_ref()) && self.task.is_none() && self.root.layer.is_some() {
            self.start_task(Work::Deps(vec![deps::Set::Sdl]));
        }
        if let Some(task) = &self.task
            && let Work::Deps(_) = task.work
        {
            let p = task.progress.lock().map(|p| p.clone()).unwrap_or_default();
            banner(ui, &format!("… {p}"), false);
        }
        banner(ui, self.t("pad_note"), false);
    }

}
