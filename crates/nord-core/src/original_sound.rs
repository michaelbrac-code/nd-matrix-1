//! ORIGINAL: one switch for the opt-in ports that bring the native engine closest to the firmware
//! emulation (the plugin's `fwx_original_v2` parameter and the ORIGINAL button of the top bar).
//!
//! The synth part is the switch set `SW` of `docs/research/synth-census-1224-causes.md` with
//! `--synth-p verified` (run `swv` of `synth-census-2026-12-24-regressions.csv`): over 115 factory
//! programs the median score against the emulation falls from 2.40 to 1.50 (EMPIRICAL; nothing
//! here is compared with hardware). The piano, sample, delay and organ switches are ports with a
//! firmware check of their own that stay opt-in for the engine default (D22).

use crate::engine::Stage4Engine;
use crate::render_opts::FirmwareOptions;
use crate::synth::PSpec;

/// `base` with the sound defaults of test build 16 (engine of 25 December 2026): the default flips
/// made after it are off. The arpeggiator, tap tempo and volume smoothing stay as they are now.
pub fn build16_options(base: &FirmwareOptions) -> FirmwareOptions {
    let mut o = *base;
    o.piano_dyn_comp_law = false;
    o.piano_key_up = false;
    o.piano_fx1 = false;
    o.organ_level = crate::organ::OutputLevel::ModelDefault;
    o.pipe_velocity = false;
    o.b3_chain_swell = false;
    o.b3_percussion_soft_dry = false;
    o.leslie_rotor_period = false;
    o.synth_fw_voice_pool = false;
    o.synth_vibrato_law = false;
    o.legacy_synth_stage_unison = true;
    o.fx.compressor_call_rate = false;
    o.fx.delay_loop_latency = false;
    o.fx.delay_fb_space = false;
    o.fx.delay_fb_vibe = false;
    o.fx.delay_fb_ens = false;
    o.fx.delay_fb_chorus = false;
    o.fx.mod2_fw_rate = false;
    o.fx.mod2_unit_words = false;
    o
}

/// What the plugin and the app start with: [`build16_options`] over the default options and the
/// file backed organ tables. May read the OS update file, so not for the audio thread.
pub fn start_options() -> FirmwareOptions {
    build16_options(&FirmwareOptions::default().with_default_organ_tables())
}

/// `base` with the ORIGINAL switches on. Allocates nothing.
pub fn original_options(base: &FirmwareOptions) -> FirmwareOptions {
    let mut o = *base;
    o.synth_fw_fm = true;
    o.synth_unison_sync = true;
    o.synth_filter_drive = true;
    o.synth_fw_cutoff = true;
    o.synth_lfo_unipolar = true;
    o.synth_stage3 = true;
    o.synth_p = Some(PSpec::Verified);
    o.piano_half_pedal = true;
    o.piano_release_time = true;
    o.piano_shaped_release = true;
    o.piano_soft_release = true;
    o.sample_loop_fw = true;
    o.sample_pitch_fw = true;
    o.fx.delay_fb_chorus = true;
    o.b3_percussion_soft_dry = true;
    o.percussion_b3_only = Some(true);
    o
}

/// Puts the ORIGINAL switches on, or back to what `base` says. Writes only the fields those
/// switches own: everything else of a playing engine stays. Between blocks on the audio thread;
/// call [`preload`] at engine setup first.
pub fn apply_original(engine: &mut Stage4Engine, on: bool, base: &FirmwareOptions) {
    let o = if on { original_options(base) } else { *base };
    let table = o.synth_p.and_then(PSpec::table);
    let block = o.synth_p.filter(|_| table.is_none()).map(PSpec::block);
    for s in [
        &mut engine.synth_a,
        &mut engine.synth_b,
        &mut engine.synth_c,
    ] {
        s.fw_fm_voice = o.synth_fw_fm;
        s.unison_sync = o.synth_unison_sync;
        s.fw_filter_drive = o.synth_filter_drive;
        s.fw_cutoff = o.synth_fw_cutoff;
        s.fw_lfo_unipolar = o.synth_lfo_unipolar;
        s.fw_stage3 = o.synth_stage3;
        s.p_table = table;
        s.p_block = block;
        s.sample_pitch_fw = o.sample_pitch_fw;
        s.sample_loop_fw = o.sample_loop_fw;
    }
    for p in [&mut engine.piano_a, &mut engine.piano_b] {
        p.firmware_half_pedal = o.piano_half_pedal;
        p.firmware_release_time = o.piano_release_time;
        p.firmware_soft_release = o.piano_soft_release;
        p.set_firmware_shaped_release(o.piano_shaped_release);
    }
    for c in &mut engine.fx_chains {
        c.firmware_fx.delay_fb_chorus = o.fx.delay_fb_chorus;
    }
    for organ in [&mut engine.organ_a, &mut engine.organ_b] {
        organ.set_percussion_soft_dry(o.b3_percussion_soft_dry);
        organ.set_percussion_b3_only(o.percussion_b3_only.unwrap_or(false));
    }
}

/// Reads what the switches take from the user's OS update file, so that turning ORIGINAL on later
/// reads no file. Changes no sound. Not real-time safe.
pub fn preload(engine: &mut Stage4Engine) {
    for piano in [&mut engine.piano_a, &mut engine.piano_b] {
        let on = piano.firmware_shaped_release;
        piano.set_firmware_shaped_release(true);
        piano.set_firmware_shaped_release(on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{SynthOscMode, VaWaveform};

    #[test]
    fn the_set_is_the_documented_command_line() {
        let args: Vec<String> = [
            "--synth-fw-fm",
            "--synth-unison-sync",
            "--synth-filter-drive",
            "--synth-fw-cutoff",
            "--synth-lfo-unipolar",
            "--synth-stage3",
            "--synth-p",
            "verified",
            "--firmware-piano-half-pedal",
            "--firmware-piano-release-time",
            "--firmware-piano-shaped-release",
            "--firmware-piano-soft-release",
            "--sample-loop-fw",
            "--sample-pitch",
            "fw",
            "--fx-delay-fb-chorus",
            "--b3-percussion-soft-dry",
            "on",
            "--percussion-b3-only",
            "on",
        ]
        .map(String::from)
        .to_vec();
        let line = FirmwareOptions::from_args(&args).unwrap();
        let none = FirmwareOptions::from_args(&[]).unwrap();
        assert_eq!(original_options(&none), line);
    }

    /// Every flip since test build 16 that changes the sound is off, and only those.
    #[test]
    fn build16_turns_the_later_flips_off() {
        let base = FirmwareOptions::default();
        let o = build16_options(&base);
        assert!(!o.piano_key_up && !o.piano_fx1 && !o.synth_vibrato_law && !o.fx.mod2_fw_rate);
        assert!(o.synth_arp_step_law && o.tap_tempo && o.master_volume_smooth);
        let mut e = Stage4Engine::new(48_000.0);
        o.apply_exact(&mut e);
        assert!(!e.firmware_piano_fx1 && !e.synth_a.fw_vibrato_law);
        assert_eq!(build16_options(&o), o);
    }

    /// A pad like the factory ones: two ANALOG layers and an FM layer, Unison 3.
    fn pad(on: bool) -> Vec<f32> {
        let mut e = Stage4Engine::new(48_000.0);
        preload(&mut e);
        e.synth_a.osc_mode = SynthOscMode::Analog;
        e.synth_a.waveform = VaWaveform::Saw;
        e.synth_b.osc_mode = SynthOscMode::Fm;
        e.synth_b.fw_fm_program = crate::synth::FmProgram::select(2, 1, 3);
        for level in &mut e.layer_levels {
            level.base = 0.8;
        }
        apply_original(&mut e, on, &FirmwareOptions::default());
        for n in [48, 55, 60] {
            e.synth_a.note_on(n, 100);
            e.synth_b.note_on(n, 100);
        }
        (0..24_000).map(|_| e.render_frame()[0]).collect()
    }

    #[test]
    fn the_switch_changes_the_synth_and_goes_back() {
        let (off, on) = (pad(false), pad(true));
        assert!(on.iter().all(|x| x.is_finite()));
        assert!(on.iter().any(|x| x.abs() > 1e-4), "ORIGINAL is not silent");
        assert_ne!(off, on);
        let mut e = Stage4Engine::new(48_000.0);
        let base = FirmwareOptions::default();
        apply_original(&mut e, true, &base);
        assert!(e.synth_b.fw_fm_voice && e.synth_c.fw_cutoff && e.piano_a.firmware_half_pedal);
        apply_original(&mut e, false, &base);
        assert!(!e.synth_b.fw_fm_voice && !e.synth_c.fw_cutoff && !e.piano_a.firmware_half_pedal);
    }

    /// The direct writes and the option set are the same engine, on and off.
    #[test]
    fn the_writes_match_the_options() {
        let base = FirmwareOptions::default();
        for on in [true, false] {
            let render = |direct: bool| {
                let mut e = Stage4Engine::new(48_000.0);
                base.apply_exact(&mut e);
                if direct {
                    apply_original(&mut e, true, &base);
                    apply_original(&mut e, on, &base);
                } else if on {
                    original_options(&base).apply_exact(&mut e);
                }
                for level in &mut e.layer_levels {
                    level.base = 0.8;
                }
                for n in [48, 60] {
                    e.synth_a.note_on(n, 90);
                    e.piano_a.note_on(n, 90);
                    e.organ_a.note_on(n);
                }
                (0..9_600).map(|_| e.render_frame()).collect::<Vec<_>>()
            };
            assert_eq!(render(true), render(false), "ORIGINAL {on}");
        }
    }
}
