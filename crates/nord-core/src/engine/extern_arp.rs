//! Keys of Extern layers and the arpeggiator that plays them on the MIDI out (manual OS v1.6x
//! p.46-47).

use super::extern_out::NO_NOTE;
use super::*;

impl Stage4Engine {
    pub(super) fn synth_mut(&mut self, i: usize) -> &mut crate::synth::SynthLayer {
        match i {
            0 => &mut self.synth_a,
            1 => &mut self.synth_b,
            _ => &mut self.synth_c,
        }
    }

    /// True when Extern layer `i` plays through its arpeggiator (manual p.47).
    pub(super) fn extern_arp(&mut self, i: usize) -> bool {
        self.synth_mut(i).arp_consumes_notes()
    }

    /// A key on Extern layer `i`: into the arpeggiator when it takes the notes, else straight out.
    /// ASSUMED: a split crossfade scales the velocity the arpeggiator holds, as for a plain note.
    pub(super) fn extern_key_on(&mut self, i: usize, note: u8, velocity: u8, route: NoteRoute) {
        if self.extern_arp(i) {
            self.synth_mut(i).note_on(note, velocity);
        } else {
            self.extern_note_on(i, note, velocity, route);
        }
    }

    /// Key release on Extern layer `i`. The layer forgets the key in either case, so no key stays
    /// held when the arpeggiator is switched while it is down.
    pub(super) fn extern_key_off(&mut self, i: usize, note: u8) {
        let arp = self.extern_arp(i);
        self.synth_mut(i).note_off(note);
        if !arp {
            self.extern_note_off(i, note);
        }
    }

    /// Before the layers render: which arpeggiators record MIDI events.
    pub(super) fn arm_extern_arps(&mut self) {
        for i in 0..3 {
            let on = self.extern_out.layers[i].enabled;
            self.synth_mut(i).set_arp_midi(on);
        }
    }

    /// After the layers render: sends what the arpeggiators played. A note already sounding is
    /// not struck again (a tied step). ASSUMED: arpeggiator notes use the Global velocity curve.
    pub(super) fn send_extern_arps(&mut self) {
        for i in 0..3 {
            let mut index = 0;
            while let Some((note, velocity)) = self.synth_mut(i).take_arp_midi(index) {
                index += 1;
                if velocity == 0 {
                    self.extern_note_off(i, note);
                } else if self.extern_out.sent_note[i][note as usize] == NO_NOTE {
                    self.extern_note_on(i, note, velocity, NoteRoute::Global);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_extern_key_goes_straight_out_and_an_arp_key_does_not() {
        for (mode, sent) in [
            (crate::synth::ArpMode::Off, 1),
            (crate::synth::ArpMode::Up, 0),
        ] {
            let mut e = Stage4Engine::new(48_000.0);
            e.synth_a.arp_mode = mode;
            e.set_layer_extern(0, true);
            e.extern_key_on(0, 60, 100, NoteRoute::Global);
            assert_eq!(e.extern_out.queue.len(), sent, "{mode:?}");
        }
    }
}
