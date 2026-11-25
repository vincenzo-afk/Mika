# 22 — Screens S23–S31: Security & Settings

## S23 Security center — `security` (entry from Home shield and Settings)
**Layout** Overall status banner (Protected / Limited + reason). Component rows (real values): Microphone (Active / Inactive) · Accessibility (Connected / Disconnected / Restricted) · Sensitive-action confirmation (Enabled / Partially disabled / Disabled) · App denylist (N restricted apps) · Password protection (Enabled — always) · Local logging (Enabled / Disabled) · Kill switch (Available — tap to test: shows how to stop) · Operating mode (Full / Deterministic / Voice-only). Rows navigate to S24–S26/S31.
**Data** `app_policy()`, permission repo, `snapshot.mode`.
**Accept** no row displays a value that isn’t read live; “Protected” only if confirmations on for all locked categories + a11y connected as applicable.

## S24 Permission details & Android protection — `security/permissions`
**Layout** Per-permission rows with status + explanation + **Fix** (opens correct Settings screen). Android protection card: accessibility connection, Advanced Protection (Enabled / Disabled / Unknown — “not supported on this Android version”), current operating mode, and plain-language list “Why some capabilities are unavailable”. **Never** shows bypass instructions; offers: open Settings, use Deterministic mode, learn more (static text).
**States** All OK · Degraded(per cause) · Unknown AAPM.
**Accept** statuses re-verified on resume; text covers each cause in `11`.

## S25 App denylist — `security/denylist`
**Layout** Search; list of restricted apps (icon, label, package, “Default” badge, lock on Mika); **Add app** (picker from `AppCatalog`); swipe/button Remove (not for locked); **Restore default restrictions** (confirm). Info: default includes banking/wallet apps, password managers, Mika.
**Actions** changes → `applyConfig(app_denylist)`; traced `config_changed`.
**States** Loading · Populated · Empty-search · Error.
**Accept** denylisted app commands are refused (`Blocked(Denylisted)`) verified in safety suite; Mika entry cannot be removed.

## S26 Confirmation preferences — `security/confirmations`
**Layout** One `SettingRow` per category (Send, Payment, Delete, Uninstall, Password, Permission, PublicPost, FinancialApp) with explanation. **Locked** categories show a lock and cannot be toggled (explain why). Others: turning off opens **warning dialog** (“Mika will be able to <x> without asking. This can’t be undone.”; requires tapping “Turn off anyway”); change traced. Master safety summary at top.
**Accept** locked toggles inert; unlocked require the dialog; engine receives `ConfirmPrefs` and enforces; defaults restore button.

## S27 Settings — `settings`
**Layout** Grouped list (cards): General · Voice & Audio · AI · Automation · Safety (→S23) · Privacy · Notifications · Performance · Macros (→S34) · Diagnostics (→S32) · Troubleshooting (→S37) · About (→S36).
**General** (page `settings/general`): Theme (System/Dark/Light), Language (System; only languages shipped), Startup behavior (open to Home / start engine on boot — requires user opt-in & `RECEIVE_BOOT_COMPLETED`). **Notifications** page: persistent notification content (state only / state + step), show Stop & Pause actions (Stop always on; not removable), channel settings shortcut.
**Rule** Every control maps to `SettingsStore` and (if engine-relevant) `EngineConfig`; no decorative toggles.

## S28 Voice settings (+Audio) — `settings/voice`
Controls: Wake word enabled · Wake-word sensitivity (slider 0–1) · Wake phrase (shown read-only unless Whistle supports changes) · Wake-word availability status (Available / Whistle not loaded) · Speech-recognition status · Spoken responses on/off · TTS voice picker (system voices; “No offline voice installed” → link to install) · Earcon on/off · Test buttons: **Test wake word** (live level + detection feedback), **Test voice** (speak sample).
**Accept** changes call `applyConfig`; tests give real results; sensitivity applied without restart if supported (else “requires restart” message from `ConfigApplyResult`).

## S29 AI settings — `settings/ai`
Controls: Vision mode (Auto / Always / Never — explanation each) · Laya judge (On/Off; disabled with reason if not installed) · Model backend (Auto / GPU / CPU; availability shown) · Model loading (Load at start / Load on demand → `lazy_load_models`) · Judge threshold (advanced).
**Accept** all map to `EngineConfig`; unavailable options disabled with reason.

## S30 Automation settings — `settings/automation`
Controls: Maximum steps (5–30) · Per-step timeout (3–20 s) · Overall task timeout (30–300 s) · Loop detection on/off (warn when off) · Retry policy (0–2 retries) · User macros (→ S34). Reset to defaults.
**Accept** values validated against engine bounds; engine honors them (test).

## S31 Privacy settings — `settings/privacy`
Controls: Tracing on/off · Trace retention (7/30/90 days/Keep none) · Redaction (on; turning off = warn) · Debug logging (off; warn it stores more detail) · Conversation history on/off. **Data deletion** section: Clear traces · Clear conversation · Clear macros · Clear all app data (each confirm; show counts deleted). Offline verification card: “No network permission: ✔ (Release)”, link to S32 airplane-mode diagnostic.
**Accept** retention enforced by `purge_traces` on schedule/app start; deletions verifiable on disk; “Clear all” returns to onboarding.
