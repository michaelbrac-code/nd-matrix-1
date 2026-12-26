//! `Edt_Com_kMasterClockKbdSync`: the firmware restarts the Master Clock position word on a key.
//!
//! VERIFIED (LLE, `tools/lle_pump_clock.py`, `docs/research/pump-clock-boot-pools.md`): with the
//! stored value 2 the ARM zeroes the idle PNO position word and moves the live pointer to it on the
//! first key after all keys were released; a key pressed while another is held does not, and the
//! values 0 and 1 did not restart. A released key that the sustain pedal still holds counts as
//! held; the pedal down with nothing sustained does not block the restart (VERIFIED, five ARM runs,
//! `docs/research/pump-clock-boot-pools.md` s4). ASSUMED: a sostenuto hold counts the same way,
//! and a key that no layer receives does not restart.

use super::Stage4Engine;

/// The stored value that restarts the clock. VERIFIED (module note).
const RESTART: u8 = 2;

impl Stage4Engine {
    /// Whether the next key that sounds restarts the Master Clock: the program asks for it and no
    /// key is down or sustained. Call before the key is counted.
    pub(super) fn key_restarts_clock(&self) -> bool {
        self.clock_kbd_sync == RESTART
            && self
                .note_hold_counts
                .iter()
                .all(|c| c.iter().all(|n| n.iter().all(|&held| held == 0)))
            && self.pedals.held.iter().all(|&deferred| deferred == 0)
            && !self.piano_a.pedal_sustains_a_note()
            && !self.piano_b.pedal_sustains_a_note()
    }

    /// Restarts the PUMP clock word of every chain (`FirmwareFx::pump_clock_kbd_restart`).
    pub(super) fn restart_master_clock(&mut self) {
        for fx in self.fx_chains.iter_mut() {
            fx.restart_pump_clock();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::LayerInitTarget;
    use crate::midi::MidiEvent;

    fn engine(value: u8, switch: bool) -> Stage4Engine {
        let mut e = Stage4Engine::new(48_000.0);
        e.layer_init(LayerInitTarget::SynthA);
        let mut prog = crate::cbin::ProgramDecoded::default();
        prog.global.master_clock_kbd_sync = value;
        e.apply_program(&prog);
        e.layer_init(LayerInitTarget::SynthA);
        for fx in e.fx_chains.iter_mut() {
            fx.firmware_fx.pump_clock_law = true;
            fx.firmware_fx.pump_clock_kbd_restart = switch;
        }
        e
    }

    fn key(e: &mut Stage4Engine, note: u8, down: bool) {
        let channel = 0;
        e.handle_midi(if down {
            MidiEvent::NoteOn {
                channel,
                note,
                velocity: 90,
            }
        } else {
            MidiEvent::NoteOff {
                channel,
                note,
                velocity: 0,
            }
        });
    }

    fn run(e: &mut Stage4Engine) -> Vec<u32> {
        for _ in 0..2000 {
            e.render_frame();
        }
        e.fx_chains.iter().map(|c| c.pump_clock_word()).collect()
    }

    #[test]
    fn value_2_restarts_every_chain_on_the_first_key_only() {
        let mut e = engine(2, true);
        let before = run(&mut e);
        assert!(before.iter().all(|&w| w > 0 && w == before[0]));
        key(&mut e, 60, true);
        assert!(e.fx_chains.iter().all(|c| c.pump_clock_word() == 0));
        let held = run(&mut e);
        key(&mut e, 64, true);
        assert_eq!(e.fx_chains[0].pump_clock_word(), held[0], "a key is held");
        key(&mut e, 60, false);
        key(&mut e, 64, false);
        let idle = run(&mut e);
        assert!(idle[0] > held[0], "releasing does not restart");
        key(&mut e, 67, true);
        assert_eq!(e.fx_chains[0].pump_clock_word(), 0);
    }

    fn pedal(e: &mut Stage4Engine, value: u8) {
        e.handle_midi(MidiEvent::ControlChange {
            channel: 0,
            controller: crate::midi::cc::SUSTAIN_PEDAL,
            value,
        });
    }

    /// The ARM runs of `pump-clock-boot-pools.md` s4, on a synth layer and on a piano layer.
    #[test]
    fn a_sustained_note_counts_as_held_and_an_idle_pedal_does_not() {
        for target in [LayerInitTarget::SynthA, LayerInitTarget::PianoA] {
            let mut e = engine(2, true);
            e.layer_init(target);
            run(&mut e);
            // the pedal goes down after all keys are up: the next key restarts
            pedal(&mut e, 127);
            key(&mut e, 60, true);
            assert_eq!(e.fx_chains[0].pump_clock_word(), 0, "{target:?}");
            run(&mut e);
            key(&mut e, 60, false);
            let sustained = run(&mut e);
            key(&mut e, 62, true);
            assert_eq!(e.fx_chains[0].pump_clock_word(), sustained[0], "{target:?}");
            key(&mut e, 62, false);
            pedal(&mut e, 0);
            run(&mut e);
            key(&mut e, 64, true);
            assert_eq!(e.fx_chains[0].pump_clock_word(), 0, "{target:?}");
        }
    }

    #[test]
    fn other_values_and_the_default_never_restart() {
        for (value, switch) in [(0, true), (1, true), (2, false)] {
            let mut e = engine(value, switch);
            let before = run(&mut e);
            key(&mut e, 60, true);
            assert_eq!(
                e.fx_chains[0].pump_clock_word(),
                before[0],
                "{value} {switch}"
            );
        }
    }

    #[test]
    fn the_stored_value_travels_with_the_program_state() {
        let mut e = engine(2, true);
        let mut state = e.capture_state();
        e.clock_kbd_sync = 0;
        e.swap_state(&mut state, crate::engine::StateMask::PROGRAM);
        assert_eq!(e.clock_kbd_sync, 2);
    }
}
