# Verification Log (copy to docs/VERIFICATION_LOG.md)
For each item: **claim → what you found → evidence (URL/commit/command output) → decision**.

| # | Claim | Result (Confirmed / Partially / Not found) | Evidence | Decision / ADR |
|---|---|---|---|---|
| 1 | Cactus engine exists, Android + Vulkan | | | |
| 2 | `cactus-rs` crate exists & usable | | | |
| 3 | Whistle model (wake + STT) obtainable/licensed | | | |
| 4 | Needle 3 (tool calling) obtainable/licensed | | | |
| 5 | Mirage (vision JSON) obtainable/licensed | | | |
| 6 | Laya via ONNX Runtime | | | |
| 7 | UniFFI + JNA loads on device | | | |
| 8 | AAPM API names/behavior | | | |
| 9 | Foreground-service mic start rules | | | |
| 10 | Needle accuracy probe (valid-JSON %, correct-action %) | | | |

## Model I/O formats observed
(paste real examples; update docs/05 and docs/07 if different)

## Versions pinned
Rust __ · UniFFI __ · cactus-rs __ · NDK __ · AGP __ · Kotlin __ · Compose BOM __ · Hilt __
