//! The colour of the stage panel: blue, or red when the user chose it in the panel's own bar. The
//! EDITOR view keeps its colours.

use egui::Color32;
use std::sync::atomic::{AtomicBool, Ordering};

static RED: AtomicBool = AtomicBool::new(false);

/// ASSUMED: our own choice, a light that reads on both red plates.
const IVORY: Color32 = Color32::from_rgb(255, 224, 170);

pub fn is_red() -> bool {
    RED.load(Ordering::Relaxed)
}

pub fn set_red(red: bool) {
    RED.store(red, Ordering::Relaxed);
}

/// Lit accent LEDs and pointers.
pub fn accent() -> Color32 {
    if is_red() {
        IVORY
    } else {
        crate::style::LED_ACCENT
    }
}

/// Behind the plate.
pub fn background() -> Color32 {
    if is_red() {
        Color32::from_rgb(24, 6, 9)
    } else {
        crate::style::CHASSIS_DARK
    }
}
