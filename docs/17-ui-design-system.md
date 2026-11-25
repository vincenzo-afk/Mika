# 17 — UI Design System

Direction: **minimal, futuristic, premium, functional, distraction-free.** Dark-first; light mode supported (follows system). One cohesive product, not 37 unrelated screens.

## 1. Color tokens (`ui/theme/Color.kt`, expose via `MikaTheme.colors`; never use raw hex in screens)
| Token | Dark | Light | Use |
|---|---|---|---|
| `background` | `#090B0A` | `#F6FAF7` | screen background |
| `surface` | `#151A17` | `#FFFFFF` | cards |
| `surfaceElevated` | `#262D29` | `#EAF1EC` | sheets, chips, inputs |
| `border` | `#2F3833` | `#D5E0D9` | subtle 1dp borders |
| `accent` | `#9AE6B4` | `#1F7A4D` | primary actions, active states |
| `onAccent` | `#07130C` | `#FFFFFF` | text on accent |
| `textPrimary` | `#E8EEEA` | `#0E1511` | |
| `textSecondary` | `#9AA7A0` | `#4A5A51` | |
| `textDisabled` | `#5C6862` | `#8A9A91` | |
| `success` | = accent | = accent | completed |
| `warning` | `#F2C46D` | `#8A5A00` | needs attention, awaiting |
| `error` | `#F28B82` | `#B3261E` | failed, destructive |
| `info` | `#8AB4F8` | `#1A56B0` | neutral info |
Contrast: all text/background pairs ≥ 4.5:1 (7:1 for body in dark). Unit test asserts the pairs.
State colors: Idle/Ready=accent dim · Listening=accent · Processing=info · Executing=accent bright · Awaiting=warning · Failed=error · Cancelled=textSecondary.

## 2. Typography
Inter (bundled `res/font`, OFL license listed in S36; fall back to system sans). Scale: Display 32/40 semibold · Headline 24/32 semibold · Title 18/24 medium · Body 16/24 regular · BodySmall 14/20 · Label 12/16 medium (caps for section headers, tracking +0.8sp). Support font scale up to 1.5×; layouts must not clip (use `Modifier.heightIn`, wrap).

## 3. Shape, spacing, elevation
4dp grid. Radius: card 16dp, sheet 24dp top, chip/button pill, orb circle. Borders 1dp `border`. Elevation: none/very subtle (use `surfaceElevated` + border instead of shadows). Screen padding 20dp (16dp on screens < 360dp width). Min touch target 48dp.

## 4. Components (`ui/components/`) — build once, reuse everywhere
| Component | Spec |
|---|---|
| `MikaTopBar` | title, optional back, optional actions; large title on root screens |
| `MikaBottomBar` | Home · Assistant · Activity · Models · Settings; icons+labels; selected = accent pill |
| `MikaCard` | surface, 16dp radius, 1dp border, optional header/footer, clickable variant |
| `StatusChip` | dot + label; variants per state color |
| `MikaOrb` | central AI orb (see §5) |
| `MicButton` | 72dp circular FAB-like, mic icon, states idle/listening/disabled; long-press not required |
| `PermissionCard` | icon, title, why-text, `StatusChip` (Granted/Needed/Unavailable), primary button |
| `ModelCard` | name, purpose, size, version, checksum badge, load status, overflow (Remove/Reinstall) |
| `StepList` / `StepRow` | status icon (pending/in-progress spinner/done/failed/waiting), title, detail, duration |
| `ActivityRow` | command, time, app, outcome chip, actions count, duration |
| `ConfirmSheet` | bottom sheet/modal: action, app, content, reason, Approve/Reject |
| `SettingRow` | switch/slider/choice/navigation variants with supporting text |
| `SectionHeader` | uppercase Label |
| `EmptyState`, `ErrorState`, `LoadingState` | icon + message + action |
| `Banner` | inline warning/info with action (mode degraded, engine restarted) |
| `MetricTile` | label, value, unit; shows "Unavailable" for null |
| `Waveform` | mini waveform bars driven by real `input_level` |
| `StopButton` | always-visible destructive-outlined pill during execution |

## 5. Orb & motion (honest animation)
`MikaOrb(state, level)`:
- Idle/Ready: slow breathing (scale 1.00→1.03, 4 s), accent dim.
- Listening: radius/glow driven by real `input_level` (0..1) smoothed; if `input_level` is null show static listening ring (no fake pulsing).
- Processing states: calm rotating arc (indeterminate) + label of the *actual* state name; no percent.
- Executing: steady glow + small step counter from real steps.
- Awaiting: warning ring, no animation beyond a slow pulse.
- Failed/Cancelled: brief shake/fade then settle.
Transitions 200–300 ms ease; respect “remove animations” accessibility setting (static variants). Never loop animations that imply progress without engine state.

## 6. Layout rules
- Edge-to-edge with system bar insets; bottom bar hidden on onboarding/modal flows.
- Support width ≥ 320dp; at < 360dp collapse two-column grids to one; quick-action row scrolls horizontally.
- Landscape: Home/Assistant remain usable (scroll); tablets: max content width 640dp centered.
- Primary action bottom-aligned within thumb zone on onboarding.

## 7. Iconography
Material Symbols Rounded (vector drawables bundled; no runtime network). One weight (400), 24dp default.

## 8. Accessibility
TalkBack labels for every icon/button; state announcements via `liveRegion` for engine state changes (polite) and for confirmation requests (assertive); touch targets ≥ 48dp; no color-only status (icon + text); focus order logical; support font scale 1.5; reduced motion; high-contrast safe tokens.

## 9. Copy tone
Short, calm, concrete (“Opening Settings.”). Never anthropomorphic claims about “thinking”. Errors say what happened + one recovery action. All strings in `strings.xml` (en default; structure ready for localization).

## 10. Interaction principles (binding)
1 Keep Home uncluttered · 2 Mic always one tap away · 3 Execution status always visible (in-app chip + notification) · 4 Stop always present during execution · 5 Sensitive ops require explicit approval · 6 Every permission explained · 7 No fake reasoning/statistics · 8 Works on small screens · 9 Dark first, light supported.
