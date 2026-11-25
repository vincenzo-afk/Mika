# 05 — Model Layer (`mika-models`)

> Model names/sizes come from the source blueprint and are **unverified**. Traits + fallbacks guarantee the project can finish regardless.

## 1. Traits
```rust
pub trait SpeechModel: Send { fn feed(&mut self, pcm:&[i16])->SpeechEvent; fn reset(&mut self); fn set_sensitivity(&mut self, s:f32); }
   // SpeechEvent: WakeWord | Partial(String) | Final(String) | Silence | Level(f32)
pub trait VisionModel: Send { fn analyze(&mut self, shot:&Screenshot)->Result<VisionContext,ModelError>; }
pub trait ToolModel:   Send { fn plan(&mut self, req:&PlanRequest)->Result<ToolCall,ModelError>; }
pub trait JudgeModel:  Send { fn rank(&mut self, req:&JudgeRequest)->Result<Vec<(NodeId,f32)>,ModelError>; }
pub trait ModelBackend { fn id(&self)->&'static str; fn available(&self)->BackendAvailability; }
```

## 2. Models
| Id | Role | Size (claimed) | Backend | Required |
|---|---|---|---|---|
| `whistle` | wake word + STT | ~16.9 MB | Cactus | yes |
| `needle-3` | tool calling | 8–29 MB | Cactus | yes (Full mode) |
| `mirage` | vision → JSON | ~22 MB | Cactus | recommended (vision tasks) |
| `laya` | judge | ~421M params | ONNX Runtime | optional |

## 3. ModelManager (powers S20–S22)
```rust
pub struct ModelStatus { pub id:ModelId, pub display_name:String, pub purpose:String, pub required:bool,
  pub state: ModelState /*Missing|Imported|Verifying|Verified|Loading|Loaded|Error*/,
  pub version:Option<String>, pub size_bytes:Option<u64>, pub sha256_expected:Option<String>, pub checksum:ChecksumStatus /*Unknown|Ok|Mismatch*/,
  pub backend:Option<String>, pub backend_available:BackendAvailability, pub last_loaded_ms:Option<u64>,
  pub memory_bytes:Option<u64> /*None if not measurable*/, pub stats:Option<ModelStats /*p50/p95 latency, calls*/>, pub error:Option<ErrorCode> }
```
Import flow: Kotlin copies chosen file (SAF `ContentResolver`) to `files/models/incoming/<id>.tmp` → `model_import(id, path)` → manifest lookup → file-format validation (magic/size) → SHA-256 vs `manifest.json` → atomic move to `models/<id>/` → status `Verified`. `model_load` runs on a worker thread, reports progress via `ModelStatusChanged`. Remove deletes files and unloads. Manifest format: `schemas/model-manifest.schema.json`. A model with unknown hash in the manifest is **not** auto-trusted: status `Imported` + `ChecksumStatus::Unknown`, loadable only after the user explicitly accepts (Dev option) — release default is block.

## 4. Cactus backend (`src/cactus/`)
- Use `cactus-rs` (safe bindings over Cactus C engine); fall back to own `bindgen` wrapper if needed.
- Android: Vulkan when `backend_pref != Cpu` and device supports; automatic CPU fallback on init failure (reported in `ModelStatus.backend`).
- One context per process; per-call timeouts via worker thread + channel; map errors to `ModelError`.
- Memory: report `memory_bytes` only if the backend exposes it; else `None`.

## 5. Contracts
**`PlanRequest`** → Needle (`goal`, `screen` text from pruner, optional `vision`, `history` of `{action,args,result}`, `tools` JSON from `schemas/tool-call.schema.json`). Output: exactly one `ToolCall`; parse via serde; one stricter retry (“JSON only”); then step failure `PlanParseError`. **Untrusted data:** screen text is wrapped in delimiters and labeled as data; the system part states tool-calling rules; policy validates regardless of model output.
**`VisionContext`** (Mirage): `{width,height,texts[{text,box,conf}],objects[{label,box,conf}],relations[{a,rel,b}]}`.
**`JudgeRequest`**: goal + candidates `{id,label,context}`; invoked only if `judge_enabled` and (top-2 score gap < 0.15 or Needle confidence < `judge_threshold`).

## 6. Fallback matrix (decide in Phase 0; record ADR)
| Missing | Fallback |
|---|---|
| Whistle | whisper.cpp tiny/base + openWakeWord/Porcupine-style keyword spotter (offline, license-checked) |
| Mirage | Android ML Kit on-device OCR (bundled model) / Tesseract; rely more on accessibility tree |
| Needle | small instruct LLM (llama.cpp) + GBNF grammar forcing `ToolCall` JSON |
| Laya | heuristic scorer (text similarity + role + proximity to focus) |
| `cactus-rs` | own `bindgen` wrapper over Cactus C headers |
| GPU | CPU path (slower; update latency budgets in doc 10) |

## 7. Mock backend (`src/mock/`)
Scripted, deterministic outputs keyed by fixture name; supports injected latency and failures. Used by all orchestrator tests and the debug `FakeEngine` scenarios.
