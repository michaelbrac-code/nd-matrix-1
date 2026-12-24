### D1486. The piano and organ level follow the firmware (listen first)

- **Status:** proposed 2026-12-24. Not to be merged without the owner's OK after listening.
- **Decided by:** pending the repo owner. The draft was asked for by the coordinating session and the owner answered "Start both new PRs".
- **Context:** against the LLE the default piano sits 7.9 dB high and Vox and Pipe organ 4 to 7 dB high ([organ-optin-lle-validation](../research/organ-optin-lle-validation.md)). On 2026-11-15 the owner preferred the default piano by ear ([D1314b](D1314b-the-remaining-verified-ports-are-the-default.md)), and the organ chain law removes the fitted gain `K` ([D334](D334-the-default-organ-level-stays-k-vox-17-organ-level-chain-and.md)), which was the owner's call.
- **Decision:** on by default as one set: `--firmware-piano-fx1` (with its receiver chain), `--organ-level chain`, `--firmware-pipe-velocity`, `--firmware-b3-chain-swell`. Opt-outs: `--legacy-piano-fx1`, `--legacy-organ-level`, `--legacy-pipe-velocity`, `--legacy-b3-chain-swell`, all covered by `--legacy-all`. The engine builds its layers with the set; a bare `OrganLayer` or `PianoLayer` is unchanged.
- **Why:** organ and piano each alone leave the balance 3 to 8 dB further off, so they move together.
- **Alternatives:** keep the default (the owner can close the pull request); the piano alone or the organ alone (rejected above); add the B3 processor (not ready: assumed parts and CPU).
- **Impact:** piano and organ get quieter against synth. The chain law lands the organ clips about 11 dB under the hardware (OQ24). Placement of the piano bus word after the layer effects is ASSUMED equivalent for linear stages. Golden `engine` and the plugin hash are re-recorded on Linux.
