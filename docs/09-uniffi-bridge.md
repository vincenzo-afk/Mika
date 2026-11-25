# 09 — UniFFI Bridge (`mika-ffi`)

Use **proc-macro style** UniFFI (`#[uniffi::export]`, `#[derive(uniffi::Record|Enum|Object)]`, `#[uniffi::export(with_foreign)]` for callbacks). Pin a UniFFI version in Phase 0 and record it.

## Cargo
```toml
[lib] crate-type=["cdylib","lib"]  name="mika_ffi"
[dependencies] uniffi={version="0.28",features=["cli"]}  mika-core={path="../mika-core"}
[[bin]] name="uniffi-bindgen" path="uniffi-bindgen.rs"
```

## Exposed surface
Mirror `04` exactly. Records/enums: `RawNode, RawUiTree, Screenshot, LoweredAction, ActionResult, EngineConfig, ConfirmPrefs, EngineSnapshot, EngineStatus, OperatingMode, EngineState, TaskView, StepView, ConfirmationView, TaskSummary, TaskQuery, TraceEvent, ModelStatus, MetricsSnapshot, DiagnosticsReport, MacroValidation, PolicyView, ErrorCode, MikaError`.
Foreign (callback) traits: `Observer, Actuator, Speaker, EngineListener, AppCatalog, DeviceInfo`.
Objects: `MikaEngine` (methods per `04` §1).
Namespace fn: `init_logging(level)`, `ffi_version() -> u32` (Kotlin asserts equality with `BuildConfig.FFI_VERSION`).

## Build & generate (`scripts/build_android.sh`)
```bash
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release -p mika-ffi
cargo run -p mika-ffi --bin uniffi-bindgen generate \
  --library target/aarch64-linux-android/release/libmika_ffi.so \
  --language kotlin --out-dir android/app/src/main/java/ai/mika/engine/bridge
```
Add `net.java.dev.jna:jna:<ver>@aar`; `System.loadLibrary("mika_ffi")` happens through generated code/JNA — verify in Phase 4 on device.

## Rules
- Audio: `Vec<i16>` 20 ms chunks. If profiling shows copy cost > 0.5 ms/frame, add a direct-ByteBuffer JNI shim (ADR).
- Screenshots: pass `bytes` once per vision step; never in the audio path.
- Callbacks invoked from non-main threads; implementations must be thread-safe and never throw across FFI (catch → return error variant).
- Every exported fn wrapped in `catch_unwind` → `MikaError::Internal`.
- Version the interface: bump `FFI_VERSION` on any record/enum/method change; Kotlin mappers (`engine/Mappers.kt`) convert generated types → UI models so UI never imports generated code.
- Large results (`get_trace`) paginated: `get_trace_page(task_id, offset, limit)` (add if traces > 500 events).
