//! Classic panel read-back: what `Stage4PanelState` says the knobs, LEDs and selector triangles of
//! the baked plate show.
//!
//! The state is shared with the Modern UI and, in the plugin, refreshed from the host parameters
//! every frame, so program loads, automation and edits made in the other view move the classic
//! controls too. A control with no state field keeps its own position (`baked_view.rs`).

use super::bay_program::model::{PresetKind, Screen};
use super::param_hint::fmt::log_lerp;
use super::param_hint::table::{DELAY_MS, EQ_DB, MID_HZ};
use super::prelude::*;
use super::ui_state::{Knob, FREQ_MAX, FREQ_MIN};
use crate::audio::{SynthEdit, SynthParam, SynthTarget};
use crate::baked::BakedPanelAssets;
use crate::modern_ui::fx_focus::modern_fx_slot;
use nord_core::fx::{mod1_rate_norm_of_hz, AmpCabinet};

/// Mod 2 rate range in Hz. VERIFIED: the scale `Stage4PanelState::apply_program` loads the stored
/// knob position with (`0.1 + 9.9 n`), checked by `every_knob_shows_the_position_it_was_set_to`.
const MOD2_HZ: (f32, f32) = (0.1, 10.0);

/// Selector tables in triangle order: left column top to bottom, then right column, as printed on
/// the plate. VERIFIED: legends of `assets/baked/panel_plate_2x.png` against the triangle `y` in
/// `panel_layout.json`, checked by `selector_triangles_run_down_the_columns`.
pub(super) const ORGAN: [OrganModel; 6] = [
    OrganModel::Farfisa,
    OrganModel::Vox,
    OrganModel::B3,
    OrganModel::Pipe1,
    OrganModel::Pipe2,
    OrganModel::B3, // B3 Bass
];
/// Position of B3 Bass in [`ORGAN`].
pub(super) const B3_BASS: usize = 5;
pub(super) const VIB: [ScannerMode; 6] = [
    ScannerMode::C2,
    ScannerMode::V3,
    ScannerMode::C3,
    ScannerMode::V2,
    ScannerMode::C1,
    ScannerMode::V1,
];
pub(super) const PIANO: [PianoCategory; 6] = [
    PianoCategory::Electric,
    PianoCategory::Upright,
    PianoCategory::Grand,
    PianoCategory::Clav,
    PianoCategory::Digital,
    PianoCategory::Misc,
];
pub(super) const MOD1: [Mod1Type; 6] = [
    Mod1Type::RingMod,
    Mod1Type::Tremolo,
    Mod1Type::AutoPan,
    Mod1Type::AutoWah,
    Mod1Type::Wah,
    Mod1Type::Pump,
];
pub(super) const MOD2: [Mod2Type; 6] = [
    Mod2Type::Chorus,
    Mod2Type::Flanger,
    Mod2Type::Phaser,
    Mod2Type::Vibe,
    Mod2Type::Ensemble,
    Mod2Type::Spin,
];
pub(super) const AMP: [AmpCabinet; 6] = [
    AmpCabinet::Small,
    AmpCabinet::Jc,
    AmpCabinet::Twin,
    AmpCabinet::ToRotary,
    AmpCabinet::LpFilter,
    AmpCabinet::HpFilter,
];
pub(super) const REVERB: [ReverbModel; 6] = [
    ReverbModel::Room,
    ReverbModel::Booth,
    ReverbModel::Spring,
    ReverbModel::Stage,
    ReverbModel::Hall,
    ReverbModel::Cathedral,
];

/// FX slot the classic effects bay edits: the one the Modern bay and the host read-back use.
pub(super) fn fx_slot(state: &Stage4PanelState) -> u8 {
    modern_fx_slot(state.fx_focus, state.fx_ui.piano_b)
}

/// The synth pot behind baked knob `idx` (pots with their own per-layer value).
pub(super) fn synth_knob(idx: usize) -> Option<Knob> {
    Some(match idx {
        7 => Knob::ArpRate,
        8 => Knob::ArpRange,
        9 => Knob::Glide,
        10 => Knob::LfoModAmt,
        11 => Knob::LfoRate,
        12 => Knob::OscCtrl,
        13 => Knob::OscEnvAmt,
        14 => Knob::FilterEnvAmt,
        _ => return None,
    })
}

/// Cutoff (Hz) and resonance of the focused Synth layer. Layer A's live in the panel state, which
/// program loads and the host write.
fn filter_of(s: &Stage4PanelState) -> (f32, f32) {
    if s.synth_ui.focus == 0 {
        (s.synth_cutoff, s.synth_resonance)
    } else {
        let l = s.synth_ui.layer();
        (l.cutoff_hz, l.resonance)
    }
}

/// Position of `v` on the logarithmic sweep `range`; the inverse of `log_lerp`.
fn log_norm(v: f32, (lo, hi): (f32, f32)) -> f32 {
    ((v / lo).max(1.0).ln() / (hi / lo).ln()).clamp(0.0, 1.0)
}

fn db_norm(db: f32) -> f32 {
    ((db - EQ_DB.0) / (EQ_DB.1 - EQ_DB.0)).clamp(0.0, 1.0)
}

/// EQ gain in dB at knob position `n`.
pub(super) fn eq_db(n: f32) -> f32 {
    EQ_DB.0 + n * (EQ_DB.1 - EQ_DB.0)
}

/// EQ mid frequency in Hz at knob position `n`.
pub(super) fn mid_hz(n: f32) -> f32 {
    log_lerp(MID_HZ.0, MID_HZ.1, n)
}

/// Mod 2 rate in Hz at knob position `n`.
pub(super) fn mod2_hz(n: f32) -> f32 {
    MOD2_HZ.0 + n * (MOD2_HZ.1 - MOD2_HZ.0)
}

/// Free delay time in ms at knob position `n`.
pub(super) fn delay_ms(n: f32) -> f32 {
    log_lerp(DELAY_MS.0, DELAY_MS.1, n)
}

/// Writes the FREQ (`Cutoff`) or RES knob position `n` into the focused Synth layer and returns
/// the engine edit.
pub(super) fn set_filter(s: &mut Stage4PanelState, freq: bool, n: f32) -> SynthEdit {
    let layer = s.synth_ui.focus.min(2);
    let param = if freq {
        let hz = log_lerp(FREQ_MIN, FREQ_MAX, n);
        s.synth_ui.layer_mut().cutoff_hz = hz;
        if layer == 0 {
            s.synth_cutoff = hz;
        }
        SynthParam::Cutoff(hz)
    } else {
        s.synth_ui.layer_mut().resonance = n;
        if layer == 0 {
            s.synth_resonance = n;
        }
        SynthParam::Resonance(n)
    };
    SynthEdit::Param(SynthTarget::Layer(layer as u8), param)
}

/// Position `0..=1` of baked knob `idx`; `None` for encoders and values the state does not hold.
pub(super) fn knob_value(idx: usize, s: &Stage4PanelState) -> Option<f32> {
    if let Some(k) = synth_knob(idx) {
        return Some(s.synth_ui.pots.stored(k));
    }
    Some(match idx {
        0 => s.master_volume,
        1 => s.rotary_drive,
        15 => log_norm(filter_of(s).0, (FREQ_MIN, FREQ_MAX)),
        16 => filter_of(s).1,
        17 => mod1_rate_norm_of_hz(s.mod1_type, s.mod1_rate),
        18 => s.mod1_amount,
        19 => ((s.mod2_rate - MOD2_HZ.0) / (MOD2_HZ.1 - MOD2_HZ.0)).clamp(0.0, 1.0),
        20 => s.mod2_amount,
        21 => s.eq_drive,
        22 => log_norm(s.eq_mid_freq, MID_HZ),
        23 => db_norm(s.eq_bass),
        24 => db_norm(s.eq_mid),
        25 => db_norm(s.eq_treble),
        26 => log_norm(s.fx_ui.chains[usize::from(fx_slot(s))].tempo_ms, DELAY_MS),
        27 => s.delay_feedback,
        28 => s.delay_mix,
        29 => s.master_comp,
        30 => s.reverb_mix,
        _ => return None,
    })
}

/// Reports the LEDs that mirror a state field as `set(id, on)`.
pub(super) fn sync_state_leds(s: &Stage4PanelState, set: &mut dyn FnMut(&str, bool)) {
    set("rotary-organ", s.organ_ui.rotary_organ);
    set("rotary-stop", s.rotary_stop);
    let fast = s.rotary_speed == RotarySpeed::Fast;
    set("rotary-fast", fast && !s.rotary_stop);
    set("rotary-slow", !fast && !s.rotary_stop);

    let organ = s.organ_ui.focus_layer;
    set("org-vib-on", s.organ_vib_of(organ).1);
    let perc = s.organ_perc_of(organ);
    set("perc-on", perc.on);
    set("perc-soft", perc.soft);
    set("perc-fast", perc.fast);
    set("perc-third", perc.third);

    let p = s.piano_ui.layer();
    set("pno-t-brt", s.piano_timbre == PianoTimbre::Bright);
    set("pno-t-mid", s.piano_timbre == PianoTimbre::Mid);
    set("pno-t-sft", s.piano_timbre == PianoTimbre::Soft);
    set("pno-softrel", s.piano_ui.soft_release[p]);
    set("pno-strres", s.string_res);
    set("pno-pednoise", s.pedal_noise);
    set("pno-touch-m", s.piano_touch == VelocityTouch::Medium);
    set("pno-touch-h", s.piano_touch == VelocityTouch::Heavy);
    let mut two = |a: &str, b: &str, n: u8| {
        set(a, n & 1 != 0);
        set(b, n & 2 != 0);
    };
    two("pno-uni-1", "pno-uni-2", s.piano_ui.unison[p]);
    two("pno-comp-1", "pno-comp-2", s.piano_ui.dyn_comp[p]);
    let l = s.synth_ui.layer();
    two("syn-uni-1", "syn-uni-2", l.unison);
    two("amp-v1", "amp-v2", l.amp_vel);
    // LFO_DESTS order: FILTER (both LEDs), PITCH, OSC CTRL, OFF.
    two(
        "lfo-d1",
        "lfo-d2",
        [3, 1, 2, 0][usize::from(l.lfo_dest & 3)],
    );

    set("secedit-led", s.section_edit());
    set("store-led", s.program_ui.store.is_active());
    let browser = |k| matches!(s.program_ui.screen, Screen::Preset { kind, .. } if kind == k);
    set("plib-org", browser(PresetKind::Organ));
    set("plib-pno", browser(PresetKind::Piano));
    set("plib-syn", browser(PresetKind::Synth));
    set("kb-hold", s.synth_ui.kb_hold);
    set("arp-run", l.arp_run);
    set("syn-mode-smp", l.sample_mode);
    set("syn-mode-ana", !l.sample_mode);
    set("v-mono", l.voice == 1);
    set("v-leg", l.voice == 2);
    // VIBRATO_MODES order: OFF, ON, DLY, WHL, A.T. (WHL and DLY), PED (DLY and ON).
    set("vib-whl", matches!(l.vib_mode, 3 | 4));
    set("vib-dly", matches!(l.vib_mode, 2 | 4 | 5));
    set("vib-on", matches!(l.vib_mode, 1 | 5));

    set(
        "fx-master-on",
        s.fx_ui.chains[usize::from(fx_slot(s))].rack_on,
    );
    set("mod1-on", s.mod1_type != Mod1Type::Off);
    set("mod2-on", s.mod2_type != Mod2Type::Off);
    set("dly-on", s.delay_on);
    set("rev-on", s.reverb_model != ReverbModel::Off);
}

/// Lights the selector triangles of the state's values. A type that is `Off` leaves its triangle
/// lit, so the ON button brings the same type back.
pub(super) fn sync_tris(s: &Stage4PanelState, assets: &BakedPanelAssets, tris: &mut [bool]) {
    let mut show = |group: &str, idx: Option<usize>| {
        let Some(idx) = idx else { return };
        for (on, t) in tris.iter_mut().zip(&assets.layout.tris) {
            if t.group == group {
                *on = t.tri_idx == idx;
            }
        }
    };
    let focus = s.organ_ui.focus_layer;
    let organ = match s.organ_model_of(focus) {
        (OrganModel::B3, true) => Some(B3_BASS),
        (model, _) => at(&ORGAN, &model),
    };
    show("org-model", organ);
    show("org-vib", at(&VIB, &s.organ_vib_of(focus).0));
    show("pno-cat", at(&PIANO, &s.piano_cat));
    show("fx-mod1", at(&MOD1, &s.mod1_type));
    show("fx-mod2", at(&MOD2, &s.mod2_type));
    show("fx-rev", at(&REVERB, &s.reverb_model));
}

fn at<T: PartialEq>(table: &[T; 6], v: &T) -> Option<usize> {
    table.iter().position(|x| x == v)
}

/// The lit position of selector `group`.
pub(super) fn lit_index(assets: &BakedPanelAssets, tris: &[bool], group: &str) -> Option<usize> {
    tris.iter()
        .zip(&assets.layout.tris)
        .find(|(on, t)| **on && t.group == group)
        .map(|(_, t)| t.tri_idx)
}

/// The entry of `table` whose triangle in `group` is lit, else the first.
pub(super) fn lit<T: Copy>(
    assets: &BakedPanelAssets,
    tris: &[bool],
    group: &str,
    table: &[T; 6],
) -> T {
    let i = lit_index(assets, tris, group).unwrap_or(0).min(5);
    table[i]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets() -> BakedPanelAssets {
        BakedPanelAssets::get_or_load(&egui::Context::default())
    }

    #[test]
    fn selector_triangles_run_down_the_columns() {
        let a = assets();
        for group in [
            "org-model",
            "pno-cat",
            "fx-mod1",
            "fx-mod2",
            "fx-amp",
            "fx-rev",
        ] {
            let mut col: Vec<_> = a.layout.tris.iter().filter(|t| t.group == group).collect();
            col.sort_by_key(|t| (t.dir != "left", t.px[1]));
            let order: Vec<_> = col.iter().map(|t| t.tri_idx).collect();
            assert_eq!(order, [0, 1, 2, 3, 4, 5], "{group}");
        }
    }

    #[test]
    fn triangles_follow_the_state_and_survive_an_off_type() {
        let a = assets();
        let mut tris = vec![false; a.layout.tris.len()];
        let mut s = Stage4PanelState {
            mod1_type: Mod1Type::Wah,
            organ_model: OrganModel::Vox,
            ..Default::default()
        };
        sync_tris(&s, &a, &mut tris);
        assert_eq!(lit(&a, &tris, "fx-mod1", &MOD1), Mod1Type::Wah);
        assert_eq!(lit(&a, &tris, "org-model", &ORGAN), OrganModel::Vox);
        s.mod1_type = Mod1Type::Off;
        sync_tris(&s, &a, &mut tris);
        assert_eq!(lit(&a, &tris, "fx-mod1", &MOD1), Mod1Type::Wah);
    }

    #[test]
    fn knobs_and_leds_show_the_shared_state() {
        let mut s = Stage4PanelState {
            reverb_mix: 0.21,
            perc_on: false,
            rotary_speed: RotarySpeed::Fast,
            ..Default::default()
        };
        s.synth_ui.layer_mut().lfo_dest = 0;
        assert_eq!(knob_value(30, &s), Some(0.21));
        assert_eq!(knob_value(3, &s), None, "an encoder has no position");
        let mut on = std::collections::HashMap::new();
        sync_state_leds(&s, &mut |id, v| {
            on.insert(id.to_string(), v);
        });
        assert!(on["rotary-fast"] && !on["rotary-slow"] && !on["perc-on"]);
        assert!(on["lfo-d1"] && on["lfo-d2"], "FILTER lights both");
    }
}
