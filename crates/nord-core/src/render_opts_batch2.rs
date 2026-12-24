//! Flip batch 2: the switches that move the native default onto what the firmware and the LLE do
//! (decision record of the flip batch 2 pull request). Each has a `--legacy-*` opt-out covered by
//! `--legacy-all`; the old opt-in spellings stay accepted. Only the synth cabinet reads the user's
//! OS update file: it is on where `NS4_WAVE_TABLES` names a readable one and silently off where
//! it does not (`render_opts_synth_cab.rs`); its opt-out is here.

use crate::fx::FirmwareFx;
use crate::render_opts::FirmwareOptions;

/// The synth filter cutoff factor of the default, in thousandths.
///
/// EMPIRICAL: the chip applies no per type or per wave factor to the cutoff word
/// (`docs/research/synth-cutoff-factors-vs-lle.md` s1 and s2, LLE runs, LP12 / LP24 / HP / BP
/// within 1.1 dB rms). The 16 hardware clips prefer the fitted factors (D121, 3.36 against 2.18);
/// the owner accepted that on 2026-12-23 and the gap is tracked.
pub(crate) const SYNTH_CHIP_FILTER_LAW_MILLI: u16 = 1000;

/// Opt-out of [`SYNTH_CHIP_FILTER_LAW_MILLI`]: the fitted per wave and per type factors.
/// ASSUMED: project defined spelling, like every flag below (pinned by the tests here).
const FILTER_LAW_OPT_OUT: &str = "--legacy-synth-filter-law";

struct Fx {
    opt_in: &'static str,
    opt_out: &'static str,
    field: fn(&mut FirmwareFx) -> &mut bool,
}

const FX: [Fx; 6] = [
    Fx {
        opt_in: "--fx-delay-time-fade",
        opt_out: "--legacy-delay-time-fade",
        field: |f| &mut f.delay_time_fade,
    },
    Fx {
        opt_in: "--pump-clock-kbd-restart",
        opt_out: "--legacy-pump-clock-kbd-restart",
        field: |f| &mut f.pump_clock_kbd_restart,
    },
    Fx {
        opt_in: "--fx-delay-loop-latency",
        opt_out: "--legacy-delay-loop-latency",
        field: |f| &mut f.delay_loop_latency,
    },
    Fx {
        opt_in: "--fx-mod2-unit-words",
        opt_out: "--legacy-mod2-unit-words",
        field: |f| &mut f.mod2_unit_words,
    },
    Fx {
        opt_in: "--fx-mod2-fw-rate",
        opt_out: "--legacy-mod2-fw-rate",
        field: |f| &mut f.mod2_fw_rate,
    },
    // Acts only together with `eq_comp_rate` (`fx/amp_tone.rs`).
    Fx {
        opt_in: "--fx-compressor-call-rate",
        opt_out: "--legacy-compressor-call-rate",
        field: |f| &mut f.compressor_call_rate,
    },
];

/// Opt-out of the synth units' cabinet. ASSUMED: project defined spelling.
pub(crate) const SYNTH_CAB_OPT_OUT: &str = "--legacy-synth-cab";

struct Synth {
    opt_in: &'static str,
    opt_out: &'static str,
    field: fn(&mut FirmwareOptions) -> &mut bool,
}

const SYNTH: [Synth; 4] = [
    // `--sample-pitch fw` is read by `from_args`; `equal` opts out there too.
    Synth {
        opt_in: "--sample-pitch-fw",
        opt_out: "--legacy-sample-pitch",
        field: |o| &mut o.sample_pitch_fw,
    },
    Synth {
        opt_in: "--synth-vibrato-law",
        opt_out: "--legacy-synth-vibrato-law",
        field: |o| &mut o.synth_vibrato_law,
    },
    Synth {
        opt_in: "--synth-unison-sync",
        opt_out: "--legacy-synth-unison-sync",
        field: |o| &mut o.synth_unison_sync,
    },
    Synth {
        opt_in: "--synth-layer-pan",
        opt_out: "--legacy-synth-layer-pan",
        field: |o| &mut o.synth_layer_pan,
    },
];

impl FirmwareOptions {
    /// Applies the opt-in spellings, then the opt-outs (which win). Public so `program_sweep` can
    /// apply them to both of its modes. The cutoff factor's own flags (`--synth-filter-law`,
    /// `--synth-fw-filter`) are read by `from_args`; only its opt-out is here.
    pub fn apply_batch2_args(&mut self, args: &[String]) {
        let has = |name: &str| args.iter().any(|a| a == name);
        for p in &FX {
            let on = (p.field)(&mut self.fx);
            *on |= has(p.opt_in);
            if has(p.opt_out) {
                *on = false;
            }
        }
        for p in &SYNTH {
            let on = (p.field)(self);
            *on |= has(p.opt_in);
            if has(p.opt_out) {
                *on = false;
            }
        }
        if has(SYNTH_CAB_OPT_OUT) {
            self.fx.synth_cab = false;
        }
        if has(FILTER_LAW_OPT_OUT) {
            self.synth_filter_law_milli = None;
        }
    }
}

/// Writes the FX switches of `opts` to a chain, off included (`merge_on` only switches on).
pub(crate) fn write(opts: &FirmwareFx, chain: &mut FirmwareFx) {
    let mut from = *opts;
    for p in &FX {
        let on = *(p.field)(&mut from);
        *(p.field)(chain) = on;
    }
}

/// Names each switch that differs from what `parts` implies: the synth ones are on unless named,
/// the FX ones follow `legacy-fx-ports` (off there). A cutoff factor other than the default is
/// named with its value, none with the opt-out.
pub(crate) fn summarize(opts: &FirmwareOptions, parts: &mut Vec<String>) {
    let fx_implied = !parts.iter().any(|p| p == "legacy-fx-ports");
    let mut o = *opts;
    for p in &FX {
        let on = *(p.field)(&mut o.fx);
        if on != fx_implied {
            let name = if on { p.opt_in } else { p.opt_out };
            parts.push(name.trim_start_matches("--").into());
        }
    }
    for p in &SYNTH {
        if !*(p.field)(&mut o) {
            parts.push(p.opt_out.trim_start_matches("--").into());
        }
    }
    match o.synth_filter_law_milli {
        None => parts.push(FILTER_LAW_OPT_OUT.trim_start_matches("--").into()),
        Some(SYNTH_CHIP_FILTER_LAW_MILLI) => {}
        Some(m) => parts.push(format!("synth-filter-law={:.3}", f32::from(m) / 1000.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{LayerInitTarget, Stage4Engine};

    fn parse(a: &[&str]) -> FirmwareOptions {
        let a: Vec<String> = a.iter().map(|s| (*s).to_string()).collect();
        FirmwareOptions::from_args_with_env(&a, None).unwrap()
    }

    /// The six FX switches, the four synth ones and the cutoff factor.
    fn values(o: &FirmwareOptions) -> Vec<bool> {
        let mut o = *o;
        let mut v: Vec<bool> = FX.iter().map(|p| *(p.field)(&mut o.fx)).collect();
        v.extend(SYNTH.iter().map(|p| *(p.field)(&mut o)));
        v.push(o.synth_filter_law_milli == Some(SYNTH_CHIP_FILTER_LAW_MILLI));
        v
    }

    fn engine_state(e: &Stage4Engine) -> Vec<bool> {
        let fx = |f: fn(&FirmwareFx) -> bool| e.fx_chains.iter().all(|c| f(&c.firmware_fx));
        let synth = |f: fn(&crate::synth::SynthLayer) -> bool| {
            [&e.synth_a, &e.synth_b, &e.synth_c].iter().all(|s| f(s))
        };
        vec![
            fx(|f| f.delay_time_fade),
            fx(|f| f.pump_clock_kbd_restart),
            fx(|f| f.delay_loop_latency),
            fx(|f| f.mod2_unit_words),
            fx(|f| f.mod2_fw_rate),
            fx(|f| f.compressor_call_rate),
            synth(|s| s.sample_pitch_fw),
            synth(|s| s.fw_vibrato_law),
            synth(|s| s.unison_sync),
            synth(|s| s.layer_pan_law),
            synth(|s| s.fw_filter_law == Some(1.0)),
        ]
    }

    const OPT_OUTS: [&str; 11] = [
        "--legacy-delay-time-fade",
        "--legacy-pump-clock-kbd-restart",
        "--legacy-delay-loop-latency",
        "--legacy-mod2-unit-words",
        "--legacy-mod2-fw-rate",
        "--legacy-compressor-call-rate",
        "--legacy-sample-pitch",
        "--legacy-synth-vibrato-law",
        "--legacy-synth-unison-sync",
        "--legacy-synth-layer-pan",
        FILTER_LAW_OPT_OUT,
    ];

    #[test]
    fn a_new_engine_and_the_default_options_have_every_switch_on() {
        assert_eq!(engine_state(&Stage4Engine::new(48_000.0)), [true; 11]);
        for o in [parse(&[]), parse(&["--firmware-all"])] {
            assert_eq!(values(&o), [true; 11]);
        }
        assert_eq!(parse(&[]).summary(), "defaults");
        let mut e = Stage4Engine::new(48_000.0);
        parse(&[]).apply_to(&mut e);
        assert_eq!(engine_state(&e), [true; 11]);
    }

    #[test]
    fn each_opt_out_turns_its_own_switch_off_and_names_itself() {
        for (i, flag) in OPT_OUTS.iter().enumerate() {
            let o = parse(&[flag]);
            let want: Vec<bool> = (0..11).map(|k| k != i).collect();
            assert_eq!(values(&o), want, "{flag}");
            assert!(o.summary().contains(&flag[2..]), "{}", o.summary());
            assert!(!values(&parse(&["--firmware-all", flag]))[i], "{flag}");
            let mut e = Stage4Engine::new(48_000.0);
            o.apply_to(&mut e);
            assert_eq!(engine_state(&e), want, "{flag}");
            e.layer_init(LayerInitTarget::All);
            assert_eq!(engine_state(&e), want, "Layer Init keeps {flag}");
            parse(&[]).apply_exact(&mut e);
            assert_eq!(engine_state(&e), [true; 11], "{flag} reverts");
        }
    }

    #[test]
    fn legacy_all_turns_every_switch_off() {
        let o = parse(&["--legacy-all"]);
        assert_eq!(values(&o), [false; 11]);
        let mut e = Stage4Engine::new(48_000.0);
        o.apply_to(&mut e);
        assert_eq!(engine_state(&e), [false; 11]);
        // the opt-in spellings still switch a port back on over the preset
        let o = parse(&["--legacy-all", "--synth-layer-pan", "--fx-mod2-fw-rate"]);
        assert!(o.synth_layer_pan && o.fx.mod2_fw_rate && !o.synth_unison_sync);
    }

    #[test]
    fn the_cutoff_factor_flags_still_win_over_the_default() {
        let law = |a: &[&str]| parse(a).synth_filter_law_milli;
        assert_eq!(law(&["--synth-filter-law", "0.507"]), Some(507));
        assert_eq!(law(&["--synth-fw-filter"]), Some(1015));
        assert_eq!(
            law(&["--synth-fw-filter", "--synth-filter-law", "2"]),
            Some(2000)
        );
        // the SUPER factor is one of the fitted ones, so asking for it asks for them
        assert_eq!(law(&["--synth-super-lp24", "2.0"]), None);
        // the legacy resonance position no longer comes back through the cutoff factor
        let o = parse(&["--legacy-synth-resonance"]);
        assert!(!o.synth_fw_resonance && o.synth_filter_law_milli.is_some());
        assert!(parse(&["--legacy-all", "--synth-fw-filter"]).synth_fw_resonance);
    }
}
