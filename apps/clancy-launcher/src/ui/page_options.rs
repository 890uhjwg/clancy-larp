//! The Game options page (the F10 catalogue).

use super::*;

impl App {
    /// GAME OPTIONS: the options of the menu over the game (F10) that the other pages do not
    /// choose, by F10's tabs; a change written to F10's file at once ([`options`]).
    pub(super) fn page_options(&mut self, ui: &mut egui::Ui) {
        let Some(layer) = self.root.layer.clone() else {
            banner(ui, self.t("opt_no_layer"), true);
            return;
        };
        let lang = self.lang;
        let (unavailable, not_written, next_start) = (self.t("opt_unavailable"), self.t("opt_not_written"), self.t("opt_next_start"));
        let o = &mut self.opts;
        if let Some((l, rx)) = &o.rx
            && let Ok(cat) = rx.try_recv()
        {
            o.cat = Some((*l, cat));
            o.rx = None;
            o.read = None;
        }
        if o.cat.as_ref().is_none_or(|(l, _)| *l != lang) && o.rx.as_ref().is_none_or(|(l, _)| *l != lang) {
            let (tx, rx) = channel();
            let code = lang.code();
            let asked = layer.clone();
            std::thread::spawn(move || {
                let _ = tx.send(options::load(&asked, code));
            });
            o.rx = Some((lang, rx));
        }
        let cat = match &o.cat {
            Some((l, Some(cat))) if *l == lang => cat.clone(),
            Some((l, None)) if *l == lang => {
                banner(ui, unavailable, true);
                return;
            }
            _ => {
                ui.label(RichText::new("…").font(body()).color(c::SUB));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                return;
            }
        };
        let Some(files) = options::Files::of(&layer, self.s.get("game_dir")) else {
            banner(ui, self.t("opt_no_game"), true);
            return;
        };
        let o = &mut self.opts;
        if o.files.as_ref() != Some(&files) || o.read.is_none_or(|t| t.elapsed().as_secs_f32() >= 1.0) {
            o.values = options::Values::read(&cat, &files);
            o.files = Some(files.clone());
            o.read = Some(std::time::Instant::now());
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        o.tab = o.tab.min(cat.tabs.len().saturating_sub(1));
        banner(ui, self.t("opt_intro"), false);
        // F10's tabs, as buttons that wrap.
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (n, tab) in cat.tabs.iter().enumerate() {
                let sel = self.opts.tab == n;
                let b = egui::Button::new(RichText::new(&tab.name).font(body()).color(if sel { c::WHITE } else { c::TEXT }))
                    .fill(if sel { c::ACCENT } else { c::FIELD })
                    .stroke(if sel { Stroke::NONE } else { Stroke::new(1.0, c::FIELD_LINE) })
                    .corner_radius(CornerRadius::same(5));
                if ui.add(b).clicked() {
                    self.opts.tab = n;
                }
            }
        });
        ui.add_space(6.0);
        let tab = &cat.tabs[self.opts.tab];
        if tab.untested() {
            banner(ui, self.t("opt_untested"), true);
        }
        if let Some(e) = &self.opts.error {
            banner(ui, e, true);
        }
        let managed = options::managed(&self.s);
        let mut first = true;
        let mut shown: Vec<&options::Opt> = Vec::new();
        for section in &tab.sections {
            let opts: Vec<&options::Opt> = section.opts.iter().filter(|o| !managed.contains(&o.key.as_str())).collect();
            if opts.is_empty() {
                continue;
            }
            head(ui, &section.title, first);
            first = false;
            for opt in opts {
                let values: Vec<String> = opt.values.iter().map(|v| v.0.clone()).collect();
                let labels: Vec<String> = opt.values.iter().map(|v| v.1.clone()).collect();
                let mut cur = self.opts.values.get(opt).to_owned();
                let note = if opt.when == options::When::Start { format!("{} {next_start}", opt.help) } else { opt.help.clone() };
                let mut changed = false;
                // A list that is steps of one number (a field of view, a scale, a budget) is a slider.
                let steps = slider_steps(&values);
                let default_word = self.t("b_default");
                card(ui, &opt.name, &note, true, |ui| {
                    changed = match &steps {
                        Some(steps) => step_slider(ui, &values, &labels, steps, &mut cur, default_word),
                        None => picker(ui, &format!("opt_{}", opt.key), &values, &labels, &mut cur, 250.0),
                    };
                });
                if changed {
                    let o = &mut self.opts;
                    o.error = options::write(&files, &mut o.values, opt, &cur).err().map(|e| format!("{not_written}: {e}"));
                }
                shown.push(opt);
            }
        }
        if shown.is_empty() {
            banner(ui, self.t("opt_all_elsewhere"), false);
            return;
        }
        ui.add_space(8.0);
        if button(ui, self.t("opt_reset"), false, 0.0, 30.0).on_hover_text(self.t("opt_reset_tip")).clicked() {
            let o = &mut self.opts;
            o.error = None;
            for opt in shown {
                if o.values.get(opt) != opt.default
                    && let Err(e) = options::write(&files, &mut o.values, opt, &opt.default)
                {
                    o.error = Some(format!("{not_written}: {e}"));
                }
            }
        }
    }

}
