//! The steal-priority walk order and quiet-pool gate of the String Res voice job
//! (ARM `0xC003DDC0` and `0xC00AE9E0..0xC00AEA64`, OS v1.66).
//!
//! `0xC003DDC0` sorts every voice in the pool (`0xC0540930`, 114 slots) ascending by a 32-bit
//! key built from its age check, cached DSP levels (`cur`, `peak` in `b + 100` scale where
//! `0xA0` = silence maps to `0`), and primary key-map flag:
//!
//! - bit 30 (`0x4000_0000`): `age_ticks < age_limit` (`age_limit` is `2` for flags `0x02`, `0x04`,
//!   `0x10`; `3` for `0x08`; `0` for `0x20`).
//! - bit 29 (`0x2000_0000`): `peak > 29` (-70 dB or louder).
//! - bit 28 (`0x1000_0000`): `cur > 0`.
//! - bit 27 (`0x0800_0000`): primary piano key-map voice (`(flags & 6) != 0` and active slot).
//! - bits 15..8: `cur & 0xFF`.
//! - bits 7..0: `peak & 0xFF`.
//!
//! `0xC00AE9E0` walks the sorted list from index 0, refreshing each voice's level via
//! `0xC00B6B34`, and stops at the first voice with `peak > 30` (-70 dB). If the quiet run length
//! is `<= (RESERVE_VOICES + 1) / 2` (2, with `[0xC0575890] = 4`), it returns without building any
//! resonance voices.
//!
//! EMPIRICAL (ARM disassembly and `lle_engine_run --arm-peek` on OS v1.66, one run per scenario):
//! sort key bit layout, `RESERVE_VOICES = 4`, `QUIET_MAX = 30`, and `CACHED_INIT = 100`
//! (`0x3000_6464`). The native engine approximates the SMP `cur` and `peak` bytes from
//! `key_up_level::Meter` rather than running the SMP log-compressor ISR (`0x380DD8..0x380F04`)
//! and 72-tick refresh cache (`ASSUMED`).

use super::super::{PianoLayer, PianoVoice, MAX_PIANO_VOICES};

/// EMPIRICAL (`[0xC0575890]` in `lle_engine_run --arm-peek`): voices reserved by the job.
const RESERVE_VOICES: usize = 4;
/// EMPIRICAL (`0xC00AEA54..0xC00AEA64`): quiet run must exceed `(RESERVE_VOICES + 1) / 2` (= 2).
const MIN_QUIET_EXCLUSIVE: usize = RESERVE_VOICES.div_ceil(2);
/// EMPIRICAL (`0xC00AEA44`): `cmp r3, #0x1e; ble` continues while `peak <= 30` (-70 dB).
const QUIET_PEAK_MAX: u8 = 30;
/// EMPIRICAL (`0xC003DE7C`): bit 29 is set when `peak > 29`.
const LOUD_PEAK_THRESHOLD: u8 = 29;
/// EMPIRICAL (`0xC003DDC0` / `0xC00B6B34`): cached level of an unrefreshed voice slot (`0x64`).
const CACHED_INIT_LEVEL: u8 = 100;
/// EMPIRICAL (`0xC00A9600` / `0xC00A98FC`): `field_54` age limit for voice kinds `0x02`/`0x04`/`0x10`.
const DEFAULT_AGE_LIMIT: u32 = 2;
/// ASSUMED: approximate `0xC00BD33C` round-robin age rate per millisecond (`1` tick per `2` ms);
/// not yet matched to the exact firmware timer period.
const AGE_TICKS_PER_MS: f32 = 0.5;

/// One voice's inputs to the `0xC003DDC0` sort key and `0xC00AE9E0` quiet test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Entry {
    /// Cached `cur` level used for sorting (`0..=100`).
    pub sort_cur: u8,
    /// Cached `peak` level used for sorting (`0..=100`).
    pub sort_peak: u8,
    /// Live `peak` level read by `0xC00AEA3C` (`0..=100`).
    pub live_peak: u8,
    /// `true` when `age_ticks < age_limit` (bit 30).
    pub protected_age: bool,
    /// `true` when this voice is the primary key-map voice (bit 27).
    pub primary: bool,
}

/// The 32-bit unsigned sort key computed by `0xC003DDC0`.
#[inline]
pub(super) fn sort_key(entry: Entry) -> u32 {
    let mut key = 0u32;
    if entry.protected_age {
        key |= 1 << 30;
    }
    if entry.sort_peak > LOUD_PEAK_THRESHOLD {
        key |= 1 << 29;
    }
    if entry.sort_cur > 0 {
        key |= 1 << 28;
    }
    if entry.primary {
        key |= 1 << 27;
    }
    key |= u32::from(entry.sort_cur) << 8;
    key |= u32::from(entry.sort_peak);
    key
}

/// Returns the number of quiet voices at the front of the sorted list, or `None` if the
/// `0xC00AE9E0` gate blocks building (`quiet_count <= (RESERVE_VOICES + 1) / 2`).
///
/// Sorts in place on the caller's slice (no heap allocation).
pub(super) fn quiet_run(entries: &mut [Entry]) -> Option<usize> {
    if entries.is_empty() {
        return None;
    }
    // Sort ascending by `sort_key` (same order as `0xC003DDC0`'s Shell sort).
    entries.sort_unstable_by_key(|&e| sort_key(e));
    let mut quiet = 0usize;
    for e in entries.iter() {
        if e.live_peak <= QUIET_PEAK_MAX {
            quiet += 1;
        } else {
            break;
        }
    }
    (quiet > MIN_QUIET_EXCLUSIVE).then_some(quiet)
}

/// Converts a linear voice level (`0.0..=1.0`) to the ARM `b + 100` scale (`0..=100`).
/// Silence and levels below `-99 dB` map to `0` (`0xA0` sentinel -> `0` in `0xC00B6B34`).
#[inline]
pub(super) fn level_byte(linear: f32) -> u8 {
    if linear <= 0.0 || !linear.is_finite() {
        return 0;
    }
    let db = 20.0 * linear.log10();
    if db < -99.0 {
        0
    } else {
        (db + 100.0).round().clamp(0.0, 100.0) as u8
    }
}

/// Builds the `Entry` for one `PianoVoice` slot.
fn entry_of(v: &PianoVoice, sample_rate: f32) -> Entry {
    if !v.active {
        // Inactive / free pool slot: cached `(100, 100)` (`0x3000_6464`) before refresh,
        // and `0` (`0xA0` silence) when read live by `0xC00AEA3C`.
        return Entry {
            sort_cur: CACHED_INIT_LEVEL,
            sort_peak: CACHED_INIT_LEVEL,
            live_peak: 0,
            protected_age: false,
            primary: false,
        };
    }
    // Approximate voice age ticks at 24 kHz (one round-robin step of 0xC00BD33C per ~114 ticks
    // or a few ms). Here we measure from `Meter::frames()` so brand-new voices in the same strike
    // window stay protected while older held notes are aged, with zero bytes added to PianoVoice.
    let age_ms = v.meter.frames() as f32 * 1000.0 / sample_rate.max(1.0);
    let age_ticks = (age_ms * AGE_TICKS_PER_MS) as u32;
    let is_resonance = v.resonance.is_some();
    let is_held_res = v.resonance.is_some_and(|r| !r.is_struck());
    let age_limit = if is_held_res { 0 } else { DEFAULT_AGE_LIMIT };
    let peak = level_byte(v.meter.peak());
    let cur = level_byte(v.meter.rms());
    Entry {
        sort_cur: cur,
        sort_peak: peak,
        live_peak: peak,
        protected_age: age_ticks < age_limit,
        primary: !is_resonance && !v.is_release_sample,
    }
}

impl PianoLayer {
    /// Checks the `0xC003DDC0` / `0xC00AE9E0` quiet-pool gate before building resonance voices.
    /// Fixed-size stack buffer; never allocates.
    pub(super) fn resonance_pool_allows_build(&self) -> bool {
        let mut entries = [Entry {
            sort_cur: CACHED_INIT_LEVEL,
            sort_peak: CACHED_INIT_LEVEL,
            live_peak: 0,
            protected_age: false,
            primary: false,
        }; MAX_PIANO_VOICES];
        for (dst, v) in entries.iter_mut().zip(&self.voices) {
            *dst = entry_of(v, self.sample_rate);
        }
        quiet_run(&mut entries).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle() -> Entry {
        Entry {
            sort_cur: CACHED_INIT_LEVEL,
            sort_peak: CACHED_INIT_LEVEL,
            live_peak: 0,
            protected_age: false,
            primary: false,
        }
    }

    #[test]
    fn sort_key_matches_arm_lle_words() {
        // From `lle_engine_run --arm-peek` on White Grand (OS v1.66):
        // Free/idle unrefreshed slot: `0x3000_6464`
        assert_eq!(sort_key(idle()), 0x3000_6464);
        // Lift scenario voice 0 (key 72, flags 0x02, age 10 >= 2, cur 0, peak 83): `0x2800_0053`
        let lift_v0 = Entry {
            sort_cur: 0,
            sort_peak: 0x53,
            live_peak: 0x53,
            protected_age: false,
            primary: true,
        };
        assert_eq!(sort_key(lift_v0), 0x2800_0053);
        // Chord scenario resonance voice (flags 0x10, age 17 >= 2, cur 61, peak 69): `0x3000_3D45`
        let chord_res = Entry {
            sort_cur: 0x3d,
            sort_peak: 0x45,
            live_peak: 0x45,
            protected_age: false,
            primary: false,
        };
        assert_eq!(sort_key(chord_res), 0x3000_3d45);
        // Both sort strictly ahead of idle slots (`0x3000_6464`)!
        assert!(sort_key(lift_v0) < sort_key(idle()));
        assert!(sort_key(chord_res) < sort_key(idle()));
        // A loud primary voice with cur > 0 sorts AFTER idle slots (`0x3800_xxxx > 0x3000_6464`).
        let strike_held = Entry {
            sort_cur: 0x40,
            sort_peak: 0x50,
            live_peak: 0x50,
            protected_age: false,
            primary: true,
        };
        assert!(sort_key(strike_held) > sort_key(idle()));
    }

    #[test]
    fn quiet_run_gate_blocks_when_loud_voice_sorts_first() {
        let mut pool = [idle(); 8];
        // One held primary voice with cur > 0 sorts behind idle slots -> 7 quiet -> allowed.
        pool[0] = Entry {
            sort_cur: 0x40,
            sort_peak: 0x50,
            live_peak: 0x50,
            protected_age: false,
            primary: true,
        };
        assert_eq!(quiet_run(&mut pool), Some(7));

        // A loud resonance voice (cur 61 < 100, primary false) sorts first -> blocked.
        pool[1] = Entry {
            sort_cur: 0x3d,
            sort_peak: 0x45,
            live_peak: 0x45,
            protected_age: false,
            primary: false,
        };
        assert_eq!(quiet_run(&mut pool), None);

        // Two quiet voices ahead of the loud voice still fail (<= 2).
        let mut two_quiet = [idle(); 4];
        two_quiet[0] = Entry {
            sort_cur: 0,
            sort_peak: 10,
            live_peak: 10,
            protected_age: false,
            primary: false,
        };
        two_quiet[1] = Entry {
            sort_cur: 0,
            sort_peak: 20,
            live_peak: 20,
            protected_age: false,
            primary: false,
        };
        two_quiet[2] = Entry {
            sort_cur: 0,
            sort_peak: 0x53,
            live_peak: 0x53,
            protected_age: false,
            primary: true,
        };
        assert_eq!(quiet_run(&mut two_quiet), None);
    }

    #[test]
    fn level_byte_maps_linear_to_arm_db_scale() {
        assert_eq!(level_byte(0.0), 0);
        assert_eq!(level_byte(1.0), 100);
        assert_eq!(level_byte(0.001), 40); // -60 dB -> 40
        assert_eq!(level_byte(1e-5), 0); // -100 dB -> 0
        assert_eq!(level_byte(f32::NAN), 0);
    }

    fn run(p: &mut PianoLayer, frames: usize) {
        for _ in 0..frames {
            p.render_frame();
        }
    }

    /// Fails if `|| !self.resonance_pool_allows_build()` is removed from `build_resonance_voices`.
    #[test]
    fn chord_strike_is_blocked_by_walk_order_gate() {
        let mut p = super::super::tests::layer(0);
        p.note_on(48, 90);
        p.note_on(52, 90);
        p.note_on(55, 90);
        // Let the chord's resonance voices render so they age past `DEFAULT_AGE_LIMIT` and
        // read loud on `Meter` (100 ms at 48 kHz).
        run(&mut p, 4800);
        let before = super::super::tests::voices(&p).len();
        assert!(before > 0, "chord should have created resonance voices");
        p.note_on(72, 90);
        let after = super::super::tests::voices(&p).len();
        assert_eq!(
            after, before,
            "gate must block the strike of 72 over the aged chord"
        );
    }

    /// Reproduces the `release-one-of-two` synthetic sequence (hold 48, strike 36, strike 60).
    /// Fails if `|| !self.resonance_pool_allows_build()` is removed. Note: on the real LLE the
    /// strike of 60 builds 1 partial voice (109 walked); closing this regression requires the
    /// exact SMP `cur`/`peak` meter and 72-tick refresh cache (bean `ns4-wlko`).
    #[test]
    fn two_held_keys_case_exercises_walk_order_gate() {
        let mut p = super::super::tests::layer(0);
        p.note_on(48, 90);
        run(&mut p, 4800);
        p.note_on(36, 90);
        let after_36 = super::super::tests::voices(&p);
        assert_eq!(after_36, vec![(48, None), (48, Some(1))]);
        run(&mut p, 4800);
        p.note_on(60, 90);
        let after_60 = super::super::tests::voices(&p);
        // With the current `Meter`-based gate, strike 36's aged resonance voices block strike 60.
        assert_eq!(after_60, vec![(48, None), (48, Some(1))]);
    }
}
