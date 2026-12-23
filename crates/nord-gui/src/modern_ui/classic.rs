//! The classic view: the stage panel of versions up to 0.1.9 (`panel::baked_view`) under the
//! Modern top bar, chosen with the `Stage` button there.
//!
//! Both views edit the same `Stage4PanelState` through the same `AudioCommand`s, so switching
//! never changes the sound. The top bar, the overlays and the settings are the Modern ones.

use super::state::ModernUiState;
use super::theme;
use crate::audio::AudioHandle;
use crate::panel::{baked_view, baked_zoom, Stage4PanelState};
use egui::{Color32, CornerRadius, Stroke};

/// Height (points) the bars above the plate take when the top bar fits in one row, plus the gap
/// under the plate.
const BARS_H: f32 = 76.0;

/// Window size (logical) that shows the whole plate at `width` with text size `zoom`.
pub fn window_size(width: u32, zoom: f32) -> (u32, u32) {
    let h = width as f32 / baked_view::aspect() + BARS_H * zoom;
    (width, h.round() as u32)
}

/// Draws the zoom bar and the plate, fitted to what the top bar left free.
pub(super) fn show(
    ctx: &egui::Context,
    state: &mut Stage4PanelState,
    modern: &ModernUiState,
    audio: &AudioHandle,
) {
    let now_ms = (ctx.input(|i| i.time) * 1000.0) as u32;
    state.telemetry = audio.telemetry().latest();
    state.leds.update(&state.telemetry, now_ms);
    if state.leds.needs_repaint() {
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
    }
    super::footer::handle_pc_keyboard(ctx, state, modern, audio);

    egui::TopBottomPanel::top("ndm1_classic_zoom")
        .frame(
            egui::Frame::NONE
                .fill(crate::style::CHASSIS_DARK)
                .inner_margin(egui::Margin::symmetric(10, 3)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Zoom")
                        .size(10.0)
                        .color(Color32::from_gray(190)),
                );
                baked_zoom::bar_controls(ui, &mut state.baked_zoom);
            });
        });
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(crate::style::CHASSIS_DARK))
        .show(ctx, |ui| baked_view::render_baked_panel(ui, state, audio));
}

/// The last segment of the layout switcher in the top bar: goes to the other view.
pub(super) fn switch_button(ui: &mut egui::Ui, modern: &mut ModernUiState) {
    let (label, tip) = if modern.classic_view {
        ("Modern", "Back to the Modern view")
    } else {
        ("Stage", "Show the stage keyboard panel")
    };
    let button = egui::Button::new(
        egui::RichText::new(label)
            .size(9.5)
            .strong()
            .color(theme::text_primary()),
    )
    .fill(theme::dim_accent(theme::ACCENT_PIANO, 44))
    .stroke(Stroke::new(1.0_f32, theme::ACCENT_PIANO))
    .corner_radius(CornerRadius::same(4));
    if ui
        .add_sized([0.0, 18.0], button)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
        .clicked()
    {
        modern.classic_view = !modern.classic_view;
    }
}

#[cfg(test)]
mod tests {
    use super::super::render_modern_ui;
    use super::*;
    use crate::library::BackupLibraryState;
    use crate::os_update_panel::OsUpdatePanel;
    use egui::{pos2, vec2, Event, PointerButton, RawInput, Rect, Shape};

    struct App {
        ctx: egui::Context,
        state: Stage4PanelState,
        modern: ModernUiState,
        library: BackupLibraryState,
        os_update: OsUpdatePanel,
        audio: AudioHandle,
        size: egui::Vec2,
    }

    impl App {
        fn new(size: (u32, u32)) -> Self {
            Self {
                ctx: egui::Context::default(),
                state: Stage4PanelState::default(),
                modern: ModernUiState::new(true),
                library: BackupLibraryState::new(),
                os_update: OsUpdatePanel::new(None, None),
                audio: AudioHandle::new().0,
                size: vec2(size.0 as f32, size.1 as f32),
            }
        }

        fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), self.size)),
                events,
                ..Default::default()
            };
            self.ctx.clone().run(raw, |ctx| {
                render_modern_ui(
                    ctx,
                    &mut self.state,
                    &mut self.modern,
                    &self.audio,
                    &mut self.library,
                    &mut self.os_update,
                );
            })
        }

        fn click(&mut self, label: &str) {
            let mut at = None;
            for _ in 0..2 {
                let out = self.frame(vec![]);
                at = out.shapes.iter().find_map(|s| find(&s.shape, label));
            }
            let pos = at.unwrap_or_else(|| panic!("no {label} button"));
            let press = |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            self.frame(vec![Event::PointerMoved(pos)]);
            self.frame(vec![press(true)]);
            self.frame(vec![press(false)]);
        }
    }

    fn find(shape: &Shape, label: &str) -> Option<egui::Pos2> {
        match shape {
            Shape::Text(t) if t.galley.text() == label => Some(t.visual_bounding_rect().center()),
            Shape::Vec(v) => v.iter().find_map(|s| find(s, label)),
            _ => None,
        }
    }

    #[test]
    fn the_button_switches_to_the_stage_panel_and_back() {
        let mut app = App::new((1280, 820));
        app.click("Stage");
        assert!(app.modern.classic_view);
        let has = |out: &egui::FullOutput, l: &str| {
            out.shapes.iter().any(|s| find(&s.shape, l).is_some())
        };
        app.frame(vec![]);
        let out = app.frame(vec![]);
        assert!(has(&out, "FIT"), "the zoom bar of the panel");
        assert!(
            !has(&out, "Inline"),
            "the Modern layout buttons do nothing here"
        );
        app.click("Modern");
        assert!(!app.modern.classic_view);
        app.frame(vec![]);
        assert!(has(&app.frame(vec![]), "Inline"));
    }

    /// The default plugin window: one more button must not push the right-hand controls into a
    /// second row, which takes height from the bays.
    #[test]
    fn the_top_bar_stays_one_row_in_the_default_window() {
        // The text widths, and so the free room, differ a little between screen scales.
        for scale in [1.0, 1.5, 2.0] {
            let mut app = App::new((1280, 820));
            app.ctx.set_pixels_per_point(scale);
            app.frame(vec![]);
            app.frame(vec![]);
            let out = app.frame(vec![]);
            let y = |l: &str| {
                out.shapes
                    .iter()
                    .find_map(|s| find(&s.shape, l))
                    .map(|p| p.y)
            };
            let (stage, ready) = (y("Stage").unwrap(), y("Setup").or(y("Ready")).unwrap());
            assert!((stage - ready).abs() < 6.0, "x{scale}: {stage} and {ready}");
        }
    }

    #[test]
    fn the_suggested_window_shows_the_whole_plate() {
        for width in [1440, 1600, 1900] {
            let mut app = App::new(window_size(width, 1.0));
            app.modern.classic_view = true;
            app.modern.setup_banner_dismissed = true;
            app.frame(vec![]);
            app.frame(vec![]);
            let plate = baked_view::shown_plate(&app.ctx).expect("painted");
            assert!(
                plate.width() > 0.97 * width as f32,
                "{width}: plate {plate:?}"
            );
            assert!(plate.bottom() <= app.size.y, "{width}: plate {plate:?}");
        }
    }

    #[test]
    fn the_computer_keyboard_plays_on_the_stage_panel() {
        let mut app = App::new((1280, 820));
        app.modern.classic_view = true;
        app.modern.setup_wizard_open = false;
        app.frame(vec![]);
        app.frame(vec![
            Event::WindowFocused(true),
            Event::Key {
                key: egui::Key::A,
                physical_key: Some(egui::Key::A),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        assert!(app.state.computer_kb.is_sounding(60));
    }
}
