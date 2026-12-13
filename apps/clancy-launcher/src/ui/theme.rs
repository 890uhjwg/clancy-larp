//! The launcher's look: its colours, fonts and style, and the window's icon.

use std::sync::Arc;

use eframe::egui::{self, CornerRadius, FontFamily, FontId, Stroke, vec2};

pub(super) mod ui_colors {
    use eframe::egui::Color32;
    pub const BASE: Color32 = Color32::from_rgb(14, 14, 14);
    pub const SIDE: Color32 = Color32::from_rgb(18, 18, 18);
    pub const PAGE: Color32 = Color32::from_rgb(22, 22, 22);
    pub const CARD: Color32 = Color32::from_rgb(30, 30, 30);
    pub const CARD_LINE: Color32 = Color32::from_rgb(44, 44, 44);
    pub const FIELD: Color32 = Color32::from_rgb(40, 40, 40);
    pub const FIELD_HOVER: Color32 = Color32::from_rgb(52, 52, 52);
    pub const FIELD_DOWN: Color32 = Color32::from_rgb(34, 34, 34);
    pub const FIELD_LINE: Color32 = Color32::from_rgb(70, 70, 70);
    pub const FIELD_OFF: Color32 = Color32::from_rgb(33, 33, 33);
    pub const TEXT: Color32 = Color32::from_rgb(237, 237, 237);
    pub const SUB: Color32 = Color32::from_rgb(154, 154, 154);
    pub const DIM: Color32 = Color32::from_rgb(122, 122, 122);
    pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
    pub const LINE: Color32 = Color32::from_rgb(40, 40, 40);
    pub const ACCENT: Color32 = Color32::from_rgb(200, 16, 46);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(222, 36, 66);
    pub const ACCENT_DOWN: Color32 = Color32::from_rgb(160, 12, 36);
    pub const OFF: Color32 = Color32::from_rgb(58, 58, 58);
    pub const FOCUS: Color32 = Color32::from_rgb(240, 72, 96);
    pub const GOOD: Color32 = Color32::from_rgb(102, 187, 106);
    pub const WARN: Color32 = Color32::from_rgb(230, 184, 0);
    pub const BAD: Color32 = Color32::from_rgb(236, 76, 82);
    pub const NAV_HOVER: Color32 = Color32::from_rgb(25, 25, 25);
    pub const NAV_SEL: Color32 = Color32::from_rgb(32, 32, 32);
    pub const NAV_TEXT: Color32 = Color32::from_rgb(186, 186, 186);
    pub const NAV_HINT: Color32 = Color32::from_rgb(96, 96, 96);
    pub const BANNER_TEXT: Color32 = Color32::from_rgb(206, 206, 206);
    pub const KEYCAP: Color32 = Color32::from_rgb(80, 80, 80);
}
pub(super) use ui_colors as c;

/// Point sizes of `launcher.ps1` as pixels at 96 DPI (egui scales by the screen's own).
pub(super) fn pt(points: f32) -> f32 {
    points * 96.0 / 72.0
}
pub(super) fn body() -> FontId {
    FontId::new(pt(9.75), FontFamily::Proportional)
}
pub(super) fn title_font() -> FontId {
    FontId::new(pt(10.0), FontFamily::Proportional)
}
pub(super) fn desc() -> FontId {
    FontId::new(pt(9.0), FontFamily::Proportional)
}
pub(super) fn small() -> FontId {
    FontId::new(pt(8.25), FontFamily::Proportional)
}
pub(super) fn strong() -> FontId {
    FontId::new(pt(9.0), FontFamily::Name("semibold".into()))
}
pub(super) fn cond(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("cond".into()))
}
pub(super) fn head_font(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("head".into()))
}
pub(super) fn icon(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("icons".into()))
}


/// The system fonts the launcher draws with (Segoe UI, Bahnschrift, Segoe's icons), egui's own
/// where one is missing; with `cjk`, Windows' Chinese fonts (Microsoft YaHei, JhengHei) behind
/// them, for the Chinese texts (Segoe UI has no Han characters). Loaded only then: 20 MB and more.
pub fn fonts(ctx: &egui::Context, cjk: bool) {
    let mut defs = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    let mut load = |name: &str, files: &[&str]| -> bool {
        for f in files {
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                defs.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    let ui = load("segoe", &["segoeui.ttf"]);
    let semi = load("segoe-semibold", &["seguisb.ttf"]);
    let bahn = load("bahnschrift", &["bahnschrift.ttf"]);
    let icons = load("icons", &["SegoeIcons.ttf", "segmdl2.ttf"]);
    let mut fallback: Vec<String> = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if cjk {
        for (name, files) in [("jhenghei", ["msjh.ttc", "msjh.ttf"]), ("yahei", ["msyh.ttc", "msyh.ttf"])] {
            if load(name, &files) {
                fallback.insert(0, name.to_owned());
            }
        }
    }
    let with = |first: &[&str]| -> Vec<String> { first.iter().map(|s| (*s).to_owned()).chain(fallback.iter().cloned()).collect() };
    if ui {
        defs.families.insert(FontFamily::Proportional, with(&["segoe"]));
    }
    let semibold = if semi { with(&["segoe-semibold", "segoe"]) } else { with(&["segoe"]) };
    defs.families.insert(FontFamily::Name("semibold".into()), semibold.clone());
    defs.families.insert(FontFamily::Name("cond".into()), if bahn { with(&["bahnschrift"]) } else { semibold.clone() });
    defs.families.insert(FontFamily::Name("head".into()), if bahn { with(&["bahnschrift"]) } else { semibold });
    defs.families.insert(FontFamily::Name("icons".into()), if icons { with(&["icons"]) } else { fallback.clone() });
    ctx.set_fonts(defs);
}

/// The dark style: the window's colours on egui's widgets (text fields, lists, scroll bars).
pub fn style(ctx: &egui::Context) {
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = c::PAGE;
        v.window_fill = c::CARD;
        v.extreme_bg_color = c::FIELD;
        v.override_text_color = Some(c::TEXT);
        v.selection.bg_fill = c::ACCENT;
        v.selection.stroke = Stroke::new(1.0, c::WHITE);
        v.widgets.inactive.weak_bg_fill = c::FIELD;
        v.widgets.inactive.bg_fill = c::FIELD;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, c::FIELD_LINE);
        v.widgets.inactive.corner_radius = CornerRadius::same(5);
        v.widgets.hovered.weak_bg_fill = c::FIELD_HOVER;
        v.widgets.hovered.bg_fill = c::FIELD_HOVER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, c::FIELD_LINE);
        v.widgets.hovered.corner_radius = CornerRadius::same(5);
        v.widgets.active.weak_bg_fill = c::FIELD_DOWN;
        v.widgets.active.bg_fill = c::FIELD_DOWN;
        v.widgets.active.bg_stroke = Stroke::new(1.0, c::FOCUS);
        v.widgets.active.corner_radius = CornerRadius::same(5);
        v.widgets.open.weak_bg_fill = c::FIELD;
        v.widgets.open.bg_stroke = Stroke::new(1.0, c::FOCUS);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c::CARD_LINE);
        s.spacing.item_spacing = vec2(8.0, 4.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size = vec2(40.0, 32.0);
        s.text_styles.insert(egui::TextStyle::Body, body());
        s.text_styles.insert(egui::TextStyle::Button, body());
        s.text_styles.insert(egui::TextStyle::Small, small());
    });
}

/// The window's title bar dark, its caption the header's colour (Windows 10 20H1 and later).
pub(super) fn dark_title_bar() {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, IsWindowVisible};
    unsafe extern "system" fn each(hwnd: HWND, _: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: a window of this thread; attributes of four bytes.
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                let on: u32 = 1;
                if DwmSetWindowAttribute(hwnd, 20, (&raw const on).cast(), 4) != 0 {
                    DwmSetWindowAttribute(hwnd, 19, (&raw const on).cast(), 4);
                }
                let caption: u32 = 0x000E_0E0E;
                DwmSetWindowAttribute(hwnd, 35, (&raw const caption).cast(), 4);
            }
        }
        1
    }
    // SAFETY: the windows of this thread, each given to `each`.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(each), 0) };
}

/// The window's icon: the accent's rounded square with a white C (32 x 32).
pub fn window_icon() -> egui::IconData {
    let n = 32usize;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // A rounded square (radius 7).
            let (cx, cy) = (fx.clamp(7.0, 25.0), fy.clamp(7.0, 25.0));
            let inside = (fx - cx).powi(2) + (fy - cy).powi(2) <= 49.0;
            if !inside {
                continue;
            }
            let (dx, dy) = (fx - 16.0, fy - 16.0);
            let r = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx).to_degrees();
            let ring = (6.5..=10.5).contains(&r) && !(-40.0..=40.0).contains(&angle);
            let i = (y * n + x) * 4;
            let (cr, cg, cb) = if ring { (255, 255, 255) } else { (200, 16, 46) };
            rgba[i..i + 4].copy_from_slice(&[cr, cg, cb, 255]);
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}
