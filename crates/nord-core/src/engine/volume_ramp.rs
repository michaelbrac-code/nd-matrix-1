//! De-zipper of the master volume (volume pedal / MIDI Volume).

/// ASSUMED: time of a full scale (0 to 1) change, the length of the engine's rack bypass ramp.
/// The firmware's smoothing of the volume pedal is not traced. It only shapes a change of the
/// volume: a constant volume, and the first frame of an engine, are exact.
const RAMP_SECONDS: f32 = 0.005;

/// Linear slew of a gain toward its target.
#[derive(Debug, Clone, Copy)]
pub(super) struct VolumeRamp {
    gain: Option<f32>,
    step: f32,
}

impl VolumeRamp {
    pub(super) fn new(sample_rate: f32) -> Self {
        Self {
            gain: None,
            step: 1.0 / (RAMP_SECONDS * sample_rate).max(1.0),
        }
    }

    /// The gain of the next frame.
    #[inline]
    pub(super) fn next(&mut self, target: f32) -> f32 {
        let gain = match self.gain {
            Some(g) => g + (target - g).clamp(-self.step, self.step),
            None => target,
        };
        self.gain = Some(gain);
        gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_frame_is_exact_and_a_change_takes_five_milliseconds() {
        let mut r = VolumeRamp::new(48_000.0);
        assert_eq!(r.next(0.25), 0.25);
        let out: Vec<f32> = (0..300).map(|_| r.next(1.0)).collect();
        assert!(out.windows(2).all(|w| w[1] - w[0] <= 1.0 / 240.0 + 1e-6));
        let arrived = out.iter().position(|&g| g == 1.0).unwrap();
        assert!((179..=181).contains(&arrived), "{arrived}");
    }

    #[test]
    fn the_engine_ramps_a_midi_volume_step() {
        use crate::engine::Stage4Engine;
        use crate::midi::{cc, MidiEvent};
        let mut e = Stage4Engine::new(48_000.0);
        e.render_frame();
        e.handle_midi(MidiEvent::ControlChange {
            channel: 0,
            controller: cc::VOLUME,
            value: 0,
        });
        e.render_frame();
        let gain = e.volume_ramp.gain.unwrap();
        assert!(gain > 0.99 * (1.0 - 1.0 / 240.0), "{gain}");
    }

    #[test]
    fn it_falls_as_it_rises_and_ends_on_the_target() {
        let mut r = VolumeRamp::new(48_000.0);
        r.next(1.0);
        let last = (0..300).map(|_| r.next(0.0)).last().unwrap();
        assert_eq!(last, 0.0);
    }
}
