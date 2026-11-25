# 30 — Conventions & Architecture Decision Records

## Conventions
- Commits `T<phase>.<n>: summary`. Branch per phase `phase-N-name`.
- Rust: `snake_case`, modules per concern, errors via `MikaError`, logs via `tracing` (never log user text unless `debug_logging`).
- Kotlin: `ai.mika.*`, one screen per package, `*Screen` / `*ViewModel` / `*UiState` / `*Event`.
- Strings: `screen_<id>_<name>` keys. IDs: `S11` etc. mentioned in KDoc of each screen.
- Time: epoch ms UTC in data; localized in UI.
- IDs: ULID-like `t_…` task ids.
- Docs: any contract change updates the doc + schema + tests in the same commit.

## Accepted ADRs (record new ones in `docs/DECISIONS.md` using `templates/DECISIONS.md`)
- **ADR-0001** Rust owns state/policy/traces; Compose renders. 
- **ADR-0002** Single-activity Compose + Hilt + DataStore; Room only for conversation.
- **ADR-0003** Models behind traits; mock + fallback backends mandatory.
- **ADR-0004** Locked confirmation categories: Payment, Uninstall, Password, Permission, FinancialApp cannot be disabled in v1; others warn-to-disable.
- **ADR-0005** No telephony in v1.
- **ADR-0006** No text generation; text typed into apps comes from the user (dictation/literals/macros).
- **ADR-0007** Release flavor has no INTERNET; optional `withDownloader` flavor.
- **ADR-0008** Fake engine only in `debug`; UI shows no fabricated data.
- **ADR-0009** TraceStore in Rust with per-task JSONL + meta JSON (no Room for traces).
- **ADR-0010** Accessibility screenshots via `takeScreenshot` (API 30+); no MediaProjection.
