//! Per-layer Synth SUSTPED bit (`Edt_Syn_kSustainEnable`, id `0xF8`) of a program.
//!
//! The flag is the 1-bit field at block offset `+71` of every Synth layer block (the `0x32`
//! Layer chain, field order checked against the firmware by `tools/ns4_fw_order_check.py`); the
//! blocks sit at section byte 327, bits 248 / 656 / 1064 (the blocks of [`super::kb_zone`]).
//! The firmware edit-parameter table gives the id the range 0..1 and the default **1**
//! (`docs/research/arm-edit-params.csv` row 307; piano 1, organ 0).
//!
//! Spec: `docs/specs/midi-and-control.md` (SUSTPED), evidence `docs/research/synth-sustped.md`.

use super::bitstream::BitReader;
use super::container::CbinError;

/// Number of Synth layers (A, B, C).
pub const SYNTH_LAYERS: usize = 3;

/// Block offset of the SUSTPED bit inside a Synth layer block.
/// VERIFIED (order, width, and sandwiched position): OS v1.66 `bank0_CODE.bin` `Buffer_kSynLay`
/// packs `kOctaveShift` (`+62`, 4b), `kPStickEnable` (`+66`, 1b), `kPitchStickRange` (`+67`, 4b),
/// `kSustainEnable` (`+71`, 1b), and `kVibMode` (`+72`, 3b) back to back
/// (`tools/ns4_fw_order_check.py`, 16 fields, 0 problems), and both neighbours (`octave` `+62`,
/// `vibrato_mode` `+72`) are verified 9/9 in `docs/research/data/synth-file-fields-recall.csv`
/// (`tools/arm_program_synth_fields.py`). Checked by
/// `tests::sustain_bit_sits_between_recalled_layer_neighbours`, max err 0.
pub(super) const SUSTAIN_BIT: usize = 71;

/// `(payload byte offset of the synth section, bit offset of each layer block)`.
pub(super) const SECTION: usize = 327;
pub(super) const BLOCKS: [usize; SYNTH_LAYERS] = [248, 656, 1064];

/// Firmware default of `Edt_Syn_kSustainEnable`. VERIFIED: `arm-edit-params.csv` (min 0, max 1,
/// default 1).
/// Checked by `tests::default_is_the_firmware_default_on`.
pub const DEFAULT_ON: bool = true;

/// Serde default and `Default` value: every Synth layer at the firmware default.
pub fn default_flags() -> [bool; SYNTH_LAYERS] {
    [DEFAULT_ON; SYNTH_LAYERS]
}

/// Reads the three SUSTPED bits from an 820-byte program payload.
pub fn read_flags(payload: &[u8]) -> Result<[bool; SYNTH_LAYERS], CbinError> {
    let mut out = default_flags();
    let tail = payload.get(SECTION..).ok_or(CbinError::TooShort {
        actual: payload.len(),
        min: SECTION + 1,
    })?;
    for (flag, block) in out.iter_mut().zip(BLOCKS) {
        let mut r = BitReader::new(tail);
        r.set_bit_pos(block + SUSTAIN_BIT)?;
        *flag = r.read_bits(1)? == 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_bit(buf: &mut [u8], bit: usize) {
        buf[bit / 8] |= 0x80 >> (bit % 8);
    }

    #[test]
    fn default_is_the_firmware_default_on() {
        assert_eq!(default_flags(), [true; 3]);
        let csv = include_str!("../../../../docs/research/arm-edit-params.csv");
        let default = |name: &str| -> u8 {
            csv.lines()
                .map(|l| l.split(',').collect::<Vec<_>>())
                .find(|c| c.len() > 6 && c[3] == name)
                .unwrap_or_else(|| panic!("{name}"))[6]
                .parse()
                .unwrap()
        };
        assert_eq!(default("Edt_Syn_kSustainEnable"), u8::from(DEFAULT_ON));
    }

    #[test]
    fn flags_are_read_from_the_layer_blocks() {
        let mut payload = vec![0u8; 820];
        assert_eq!(read_flags(&payload).unwrap(), [false; 3]);
        set_bit(&mut payload, SECTION * 8 + 656 + SUSTAIN_BIT);
        assert_eq!(read_flags(&payload).unwrap(), [false, true, false]);
        set_bit(&mut payload, SECTION * 8 + 248 + SUSTAIN_BIT);
        set_bit(&mut payload, SECTION * 8 + 1064 + SUSTAIN_BIT);
        assert_eq!(read_flags(&payload).unwrap(), [true; 3]);
    }

    #[test]
    fn sustain_bit_sits_between_recalled_layer_neighbours() {
        // Buffer_kSynLay: octave (+62, 4b) + pstick_en (+66, 1b) + pstick_range (+67, 4b)
        // + sustain (+71, 1b) + vibrato_mode (+72, 3b).
        assert_eq!(62 + 4 + 1 + 4, SUSTAIN_BIT);
        assert_eq!(SUSTAIN_BIT + 1, 72);
        let recall = include_str!("../../../../docs/research/data/synth-file-fields-recall.csv");
        for field in ["octave", "vibrato_mode"] {
            let rows: Vec<&str> = recall
                .lines()
                .filter(|l| l.split(',').nth(2) == Some(field))
                .collect();
            assert_eq!(rows.len(), 9, "{field}");
            assert!(rows.iter().all(|r| r.ends_with(",1")), "{field}: {rows:?}");
        }
    }

    #[test]
    fn a_short_payload_is_an_error() {
        assert!(read_flags(&[0u8; 100]).is_err());
    }
}
