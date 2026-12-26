### D1591. The PUMP clock restarts on a key by default

- **Status:** proposed (decided when the pull request is merged)
- **Decided by:** repo owner ("pode ir dando flip no q for validado contra firmware"), applied by the agent
- **Context:** with `MasterClockKbdSync` = 2 the ARM restarts the Master Clock word on a key. The port was opt-in because which keys count was untested. Four factory programs store 2, two of them with a synced PUMP.
- **Decision:** `FirmwareFx::pump_clock_kbd_restart` is on. A released note that the sustain pedal holds (organ, synth or piano) counts as held. `--legacy-pump-clock-kbd-restart` (also `--legacy-fx-ports`, `--legacy-all`) opts out.
- **Why:** five ARM runs ([pump-clock-boot-pools](../research/pump-clock-boot-pools.md) s4) show the rule; the port without the pedal part restarted where the firmware does not.
- **Alternatives:** flip the old port as it was (rejected: wrong with the pedal); keep it opt-in (rejected: the behaviour is verified).
- **Impact:** a synced PUMP in those programs ducks from the first key of a phrase. `ASSUMED`: sostenuto holds count the same way; a key no layer receives does not restart. The arpeggiator does not use the restart. Golden renders unchanged. No hardware recording.
