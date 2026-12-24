//! The piano level-law switches of the shared firmware options (`--firmware-piano-dyn-comp-law`,
//! `--firmware-piano-soft-release`, D1293; `--firmware-piano-string-res-gate`, D1373;
//! `--firmware-piano-extra-mute` and `--firmware-piano-harpsichord-touch`, D1403;
//! `--firmware-piano-release-time`, D1408; `--firmware-piano-shaped-release`). The harpsichord
//! touch is on by default (flip batch 3, `--legacy-piano-harpsichord-touch`); the others are opt-in
//! and in no bundle. Plain field writes, safe between blocks. The shaped release also reads its
//! tables on the first switch-on of a layer that was not preloaded at engine setup.

use crate::engine::Stage4Engine;
use crate::render_opts::FirmwareOptions;

/// ASSUMED: project defined spelling of the opt-out.
pub(crate) const HARPSICHORD_OPT_OUT: &str = "--legacy-piano-harpsichord-touch";

impl FirmwareOptions {
    /// Applies the opt-outs of the piano laws that are on by default (they win over opt-in
    /// spellings). Public so `program_sweep` can apply them to both of its modes.
    pub fn apply_piano_law_opt_outs(&mut self, args: &[String]) {
        if args.iter().any(|a| a == HARPSICHORD_OPT_OUT) {
            self.piano_harpsichord_touch = false;
        }
    }
}

/// Applies the switches to both piano layers.
pub fn apply_piano_laws(engine: &mut Stage4Engine, options: &FirmwareOptions) {
    for piano in [&mut engine.piano_a, &mut engine.piano_b] {
        piano.firmware_dyn_comp_law = options.piano_dyn_comp_law;
        piano.firmware_soft_release = options.piano_soft_release;
        piano.firmware_extra_mute = options.piano_extra_mute;
        piano.firmware_harpsichord_touch = options.piano_harpsichord_touch;
        piano.firmware_string_res_gate = options.piano_string_res_gate;
        piano.firmware_release_time = options.piano_release_time;
        piano.set_firmware_shaped_release(options.piano_shaped_release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_harpsichord_touch_is_the_default_with_an_opt_out_and_layer_init_keeps_it() {
        let both =
            |e: &Stage4Engine| [&e.piano_a, &e.piano_b].map(|p| p.firmware_harpsichord_touch);
        assert_eq!(both(&Stage4Engine::new(48_000.0)), [true, true]);
        assert!(FirmwareOptions::default().piano_harpsichord_touch);
        assert!(FirmwareOptions::firmware_all().piano_harpsichord_touch);
        assert!(!FirmwareOptions::legacy_all().piano_harpsichord_touch);
        let o = FirmwareOptions::from_args(&args(&[HARPSICHORD_OPT_OUT])).unwrap();
        assert!(o.summary().contains("legacy-piano-harpsichord-touch"));
        let mut e = Stage4Engine::new(48_000.0);
        o.apply_to(&mut e);
        assert_eq!(both(&e), [false, false]);
        e.layer_init(crate::engine::LayerInitTarget::All);
        assert_eq!(both(&e), [false, false]);
        FirmwareOptions::default().apply_exact(&mut e);
        assert_eq!(both(&e), [true, true]);
    }

    #[test]
    fn the_flags_are_off_in_every_bundle() {
        for o in [
            FirmwareOptions::default(),
            FirmwareOptions::firmware_all(),
            FirmwareOptions::legacy_all(),
        ] {
            assert!(!o.piano_dyn_comp_law && !o.piano_soft_release && !o.piano_string_res_gate);
            assert!(!o.piano_extra_mute);
            assert!(!o.piano_release_time && !o.piano_shaped_release);
        }
    }

    #[test]
    fn the_string_res_gate_flag_reaches_both_layers() {
        let o = FirmwareOptions::from_args(&args(&["--firmware-piano-string-res-gate"])).unwrap();
        assert!(o.summary().contains("piano-string-res-gate"));
        for exact in [false, true] {
            let mut e = Stage4Engine::new(48_000.0);
            if exact {
                o.apply_exact(&mut e);
            } else {
                o.apply_to(&mut e);
            }
            assert!(e.piano_a.firmware_string_res_gate && e.piano_b.firmware_string_res_gate);
        }
    }

    #[test]
    fn the_release_time_flag_reaches_both_layers() {
        let o = FirmwareOptions::from_args(&args(&["--firmware-piano-release-time"])).unwrap();
        assert!(o.summary().contains("piano-release-time"));
        for exact in [false, true] {
            let mut e = Stage4Engine::new(48_000.0);
            if exact {
                o.apply_exact(&mut e);
            } else {
                o.apply_to(&mut e);
            }
            assert!(e.piano_a.firmware_release_time && e.piano_b.firmware_release_time);
        }
    }

    #[test]
    fn the_shaped_release_flag_reaches_both_layers() {
        let o = FirmwareOptions::from_args(&args(&["--firmware-piano-shaped-release"])).unwrap();
        assert!(o.summary().contains("piano-shaped-release"));
        for exact in [false, true] {
            let mut e = Stage4Engine::new(48_000.0);
            if exact {
                o.apply_exact(&mut e);
            } else {
                o.apply_to(&mut e);
            }
            assert!(e.piano_a.firmware_shaped_release && e.piano_b.firmware_shaped_release);
        }
    }

    #[test]
    fn each_flag_reaches_both_layers_on_its_own() {
        let cases = [
            ("--firmware-piano-dyn-comp-law", "piano-dyn-comp-law"),
            ("--firmware-piano-soft-release", "piano-soft-release"),
            ("--firmware-piano-extra-mute", "piano-extra-mute"),
            ("--firmware-piano-string-res-gate", "piano-string-res-gate"),
        ];
        for (index, (flag, label)) in cases.into_iter().enumerate() {
            let o = FirmwareOptions::from_args(&args(&[flag])).unwrap();
            assert!(o.summary().contains(label), "{label}");
            for exact in [false, true] {
                let mut e = Stage4Engine::new(48_000.0);
                if exact {
                    o.apply_exact(&mut e);
                } else {
                    o.apply_to(&mut e);
                }
                for p in [&e.piano_a, &e.piano_b] {
                    let got = [
                        p.firmware_dyn_comp_law,
                        p.firmware_soft_release,
                        p.firmware_extra_mute,
                        p.firmware_string_res_gate,
                    ];
                    assert_eq!(got, std::array::from_fn(|i| i == index), "{flag} {exact}");
                }
            }
        }
    }
}
