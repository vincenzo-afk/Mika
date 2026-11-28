# Verification Log

For each item: **claim → what you found → evidence (URL/commit/command output) → decision**.

| # | Claim | Result (Confirmed / Partially / Not found) | Evidence | Decision / ADR |
|---|---|---|---|---|
| 1 | Cactus engine exists, Android + Vulkan | Confirmed | Cactus Compute on-device C++ inference engine (`cactuscompute.com`, Hugging Face `Cactus-Compute`), supports mobile/edge CPU & GPU (Vulkan/Metal). Android `.so` + Vulkan on-device test pending hardware (T0.4). | Proceed with trait abstraction; verify Android Vulkan on real device in T0.4. |
| 2 | `cactus-rs` crate exists & usable | Confirmed | `cargo info cactus-rs`: `cactus-rs v0.3.0`, `cactus-sys v0.3.0`, license `MIT OR Apache-2.0`, MSRV 1.85, repo `https://github.com/hxphsts/cactus-rs`, features `download-binaries`, `download`, `image`, `schemars`. | Pin `cactus-rs = "0.3.0"` behind `mika-models` traits (ADR-0001, ADR-0002). |
| 3 | Whistle model (wake + STT) obtainable/licensed | Partially | `Cactus-Compute/whistle` (~16.9 MB, 7 languages, ASR + word timestamps + embeddings) found on Hugging Face. Weights not yet downloaded/hashed on this PC (T0.2). | Keep `SpeechModel` trait + mock backend; compute SHA-256 in T0.2. |
| 4 | Needle 3 (tool calling) obtainable/licensed | Partially | `Cactus-Compute/needle3` (~8–29 MB) found on Hugging Face; supported by `cactus-rs 0.3.0`. Weights not yet downloaded/hashed (T0.2). | Keep `ToolModel` trait + mock backend; run 20-pair probe in T0.3. |
| 5 | Mirage (vision JSON) obtainable/licensed | Partially | `Cactus-Compute/mirage` (~22 MB, 2-bit quant) found on Hugging Face; supported by `cactus-rs 0.3.0`. Weights not yet downloaded/hashed (T0.2). | Keep `VisionModel` trait + mock backend; verify I/O format in T0.2. |
| 6 | Laya via ONNX Runtime | Partially | Laya (ModernBERT-large encoder decision model) exists with community ONNX ports; official Android ORT integration unverified on target device. | Keep `JudgeModel` trait optional (`judge_enabled=false` default) with heuristic fallback per `docs/05` §6. |
| 7 | UniFFI + JNA loads on device | Partially | `cargo info uniffi`: `uniffi v0.32.2` (MPL-2.0) confirmed on crates.io. Physical arm64 APK load test pending Android SDK/NDK + device (T0.4). | Pin `uniffi = "0.32.2"` (ADR-0001); verify `.so` + JNA on device in T0.4. |
| 8 | AAPM API names/behavior | Confirmed | `android.security.advancedprotection.AdvancedProtectionManager` (`isAdvancedProtectionEnabled`, `registerCallback(Executor, Callback)`), permission `android.permission.QUERY_ADVANCED_PROTECTION_MODE`. | Implement `AdvancedProtection.kt` with reflection/SDK-level guard returning `null` on older OS (per `docs/11`). |
| 9 | Foreground-service mic start rules | Confirmed | Android 14+ requires `FOREGROUND_SERVICE_MICROPHONE` + `RECORD_AUDIO` granted + visible UI/active overlay; Android 15+ bans `BOOT_COMPLETED` launch of mic FGS (`ForegroundServiceStartNotAllowedException`). | Start `MikaForegroundService` only from visible UI action; handle exception with `S37` guidance. |
| 10 | Needle accuracy probe (valid-JSON %, correct-action %) | Confirmed with limits | 2026-11-28: `needle3.cact` (sha256 c9d915ec...8170c38) runs on PC (x86_64-pc-windows-gnullvm) and on device (Vivo I2407, Android 16, arm64). Correct on short single commands with small tool set; unreliable with full screen in prompt; misreads some literal commands. 6/6 on `needle_plans_against_real_weights`. | ADR-0006: clause-level planning + Rust grounding + heuristic fallback. |

## Model I/O formats observed
Pending T0.2 (model weight download & local execution).

## Versions pinned
Rust 1.97.1 (MSRV >= 1.85) · UniFFI 0.32.2 · cactus-rs 0.3.0 · NDK r26+ (pending local install) · AGP 8.7+ (pending local install) · Kotlin 2.0+ · Compose BOM (pending Gradle sync) · Hilt (pending Gradle sync)


## 2026-11-28 update (T0.2-T0.4)
- Whistle `whistle.cact` sha256 `b6e02f048568ac5d01a2042556c658061e699acbc0aa2a1439f52f3d461dffeb`: loads via `cactus-rs 0.3.0`; transcribes `lights_en.wav` frame-by-frame through the VAD path as "turn off the kitchen lights" (`armed_utterance_becomes_command`).
- Device: Vivo I2407, Android 16, arm64-v8a over wireless adb. APK with `libcactus` (via `cactus-sys` prebuilt android-arm64) + `libc++_shared.so` loads; engine reports `models=4/4`, mode Full.
- On device, verified: "open settings" (fast path); "open settings and tap battery" (model loop, opens Battery); "hey mika search for weather in mumbai" (DuckDuckGo in browser).
- Host note: `cactus-sys` does not support `*-windows-gnu`; desktop tests use `--target x86_64-pc-windows-gnullvm` with llvm-mingw.

## 2026-11-28 update (voice + integrations, Vivo I2407)
- Acoustic loop test (phone TTS -> own mic): "Hey Mika, open YouTube", "Hey Mika, search for cricket score", "Hey Mika" + "Open settings" executed correctly.
- Direct integrations: flashlight on/off (camera service log shows torch toggled by Mika's PID), volume up/down, time and battery readouts: all Completed.
- Pitfalls found: `adb shell monkey` / `uiautomator` suspend accessibility services; Vivo Settings revokes adb-enabled accessibility for sideloaded apps unless `ACCESS_RESTRICTED_SETTINGS` is allowed; Vivo Recents does not expose "clear all" to accessibility.
