//! Deterministic fast-path router (`docs/10-execution-loop.md` §3).

use mika_actions::{Action, Direction, Toggle};

use crate::router::normalize::normalize;

/// Routing decision produced by `Understanding`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// Immediate kill/cancel command.
    Cancel,
    /// Matched a deterministic fast-path rule (no model needed).
    Fast(Action),
    /// Matched a user-defined macro by ID.
    Macro(String),
    /// Requires the on-device tool-calling model (Needle 3).
    Model(String),
}

/// Routes a raw user command through normalization and the fast-path rule table.
///
/// Macro matching can be checked before calling `route_fast`, or passed via `macro_ids`.
pub fn route_command(raw: &str, macro_aliases: &[(&str, &str)]) -> Route {
    let norm = normalize(raw);
    if norm.is_empty() {
        return Route::Model(norm);
    }

    // 1. Macro alias match (exact on normalized text).
    for (alias, macro_id) in macro_aliases {
        if norm == normalize(alias) {
            return Route::Macro((*macro_id).to_string());
        }
    }

    // 2. Fast-path rules.
    if let Some(route) = match_fast_path(&norm) {
        return route;
    }

    // Some launchers (measured: Vivo) draw Recents without exposing "clear all" to
    // accessibility, so tapping there would hit the home screen behind it. Open Recents so
    // clearing is one tap for the user, instead of tapping blindly.
    if matches!(
        norm.as_str(),
        "close all apps"
            | "close all my apps"
            | "close all my recent apps"
            | "close all recent apps"
            | "clear recent apps"
            | "clear all apps"
            | "clear my recent apps"
            | "kill all apps"
            | "close everything"
    ) {
        return Route::Fast(Action::Recents);
    }

    // 3. Common phone chores phrased many ways, rewritten into steps the planner executes.
    if let Some(goal) = chore_goal(&norm) {
        return Route::Model(goal.to_string());
    }

    // 4. Fallback to model route.
    Route::Model(norm)
}

fn match_fast_path(norm: &str) -> Option<Route> {
    // Cancel / stop
    if matches!(
        norm,
        "stop" | "cancel" | "never mind" | "nevermind" | "abort" | "halt" | "stop it"
    ) {
        return Some(Route::Cancel);
    }

    // Back
    if matches!(
        norm,
        "back" | "go back" | "navigate back" | "previous screen" | "return"
    ) {
        return Some(Route::Fast(Action::Back));
    }

    // Home
    if matches!(
        norm,
        "home" | "go home" | "go to home" | "home screen" | "return home"
    ) {
        return Some(Route::Fast(Action::Home));
    }

    // Recents
    if matches!(
        norm,
        "recents" | "recent apps" | "show recents" | "open recents" | "app switcher"
    ) {
        return Some(Route::Fast(Action::Recents));
    }

    // Notifications
    if matches!(
        norm,
        "notifications"
            | "open notifications"
            | "show notifications"
            | "pull down notifications"
            | "check notifications"
    ) {
        return Some(Route::Fast(Action::OpenNotifications));
    }

    // Quick settings
    if matches!(
        norm,
        "quick settings"
            | "open quick settings"
            | "show quick settings"
            | "pull down quick settings"
            | "control center"
    ) {
        return Some(Route::Fast(Action::OpenQuickSettings));
    }

    // Screenshot
    if matches!(
        norm,
        "take a screenshot"
            | "take screenshot"
            | "screenshot"
            | "capture screen"
            | "save screenshot"
    ) {
        return Some(Route::Fast(Action::TakeScreenshot));
    }

    // Read screen
    if matches!(
        norm,
        "read screen"
            | "read the screen"
            | "read aloud"
            | "what is on screen"
            | "whats on screen"
            | "what's on screen"
    ) {
        return Some(Route::Fast(Action::ReadScreen));
    }

    // Scroll
    if let Some(dir) = match_scroll(norm) {
        return Some(Route::Fast(Action::Scroll {
            direction: dir,
            id: None,
        }));
    }

    // Brightness
    if let Some(level) = match_brightness(norm) {
        return Some(Route::Fast(Action::SetToggle {
            setting: Toggle::Brightness,
            on: None,
            level: Some(level),
        }));
    }

    // Toggles
    if let Some((setting, on)) = match_toggle(norm) {
        return Some(Route::Fast(Action::SetToggle {
            setting,
            on: Some(on),
            level: None,
        }));
    }

    // Direct phone integrations (alarm, timer, media, volume, maps, camera, device facts).
    if let Some(cmd) = super::system::match_system(norm) {
        return Some(Route::Fast(Action::System(cmd)));
    }

    // Small talk gets a fixed spoken reply, never a screen action. Mika has no free-form text
    // generator (AGENTS.md rule 12), so these replies are canned on purpose.
    let reply = match norm {
        "thank you" | "thanks" | "thank you so much" | "thanks a lot" => Some("You're welcome."),
        "hello" | "hi" | "hey" | "hello there" => Some("Hi! What should I do?"),
        "good job" | "well done" | "nice" | "great" => Some("Thanks!"),
        _ => None,
    };
    if let Some(text) = reply {
        return Some(Route::Fast(Action::Speak { text: text.into() }));
    }

    // Web search: "search for X", "look up X", "duckduckgo X". Compound requests are excluded
    // because "open youtube and search cats" means searching inside the app.
    if !norm.contains(" and ") && !norm.contains(" then ") {
        for prefix in [
            "search the web for ",
            "search online for ",
            "search for ",
            "search ",
            "look up ",
            "duckduckgo ",
            "google ",
        ] {
            if let Some(q) = norm.strip_prefix(prefix) {
                let q = q.trim();
                if !q.is_empty() {
                    return Some(Route::Fast(Action::WebSearch {
                        query: q.to_string(),
                    }));
                }
            }
        }
    }

    // Open app. Compound requests ("open settings and tap battery") are multi-step: leave them
    // to the model loop rather than treating the whole tail as an app name.
    if norm.contains(" and ") || norm.contains(" then ") {
        return None;
    }
    for prefix in ["open ", "launch ", "start "] {
        if let Some(rest) = norm.strip_prefix(prefix) {
            let app = rest.trim();
            if !app.is_empty() {
                return Some(Route::Fast(Action::OpenApp {
                    name: Some(app.to_string()),
                    package: None,
                }));
            }
        }
    }

    None
}

/// Multi-step chores as clause lists the planner runs one by one ("recents then tap clear all").
fn chore_goal(norm: &str) -> Option<&'static str> {
    match norm {
        "clear notifications"
        | "clear all notifications"
        | "clear my notifications"
        | "dismiss all notifications" => Some("open notifications then tap clear all"),
        _ => None,
    }
}

fn match_scroll(norm: &str) -> Option<Direction> {
    match norm {
        "scroll up" | "swipe up" | "page up" | "go up" | "move up" => Some(Direction::Up),
        "scroll down" | "swipe down" | "page down" | "go down" | "move down" => {
            Some(Direction::Down)
        }
        "scroll left" | "swipe left" | "page left" => Some(Direction::Left),
        "scroll right" | "swipe right" | "page right" => Some(Direction::Right),
        _ => None,
    }
}

fn match_brightness(norm: &str) -> Option<u8> {
    let rest = norm
        .strip_prefix("set brightness to ")
        .or_else(|| norm.strip_prefix("set the brightness to "))
        .or_else(|| norm.strip_prefix("brightness to "))
        .or_else(|| norm.strip_prefix("brightness "))
        .or_else(|| norm.strip_prefix("change brightness to "))?;
    let num_str = rest
        .trim()
        .trim_end_matches('%')
        .trim_end_matches("percent")
        .trim();
    let val: u32 = num_str.parse().ok()?;
    if val <= 100 {
        Some(val as u8)
    } else {
        None
    }
}

fn match_toggle(norm: &str) -> Option<(Toggle, bool)> {
    let (on, rest) = if let Some(r) = norm
        .strip_prefix("turn on ")
        .or_else(|| norm.strip_prefix("switch on "))
        .or_else(|| norm.strip_prefix("enable "))
    {
        (true, r)
    } else if let Some(r) = norm
        .strip_prefix("turn off ")
        .or_else(|| norm.strip_prefix("switch off "))
        .or_else(|| norm.strip_prefix("disable "))
    {
        (false, r)
    } else if let Some(r) = norm
        .strip_prefix("turn ")
        .and_then(|s| s.strip_suffix(" on"))
    {
        (true, r)
    } else {
        let r = norm
            .strip_prefix("turn ")
            .and_then(|s| s.strip_suffix(" off"))?;
        (false, r)
    };

    let target = rest.trim().trim_start_matches("the ");
    let setting = match target {
        "wifi" | "wi-fi" | "wi fi" => Toggle::Wifi,
        "bluetooth" => Toggle::Bluetooth,
        "flashlight" | "torch" => Toggle::Flashlight,
        "do not disturb" | "dnd" => Toggle::Dnd,
        "airplane mode" | "flight mode" | "airplane" => Toggle::Airplane,
        _ => return None,
    };
    Some((setting, on))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fast(cmd: &str) -> Action {
        match route_command(cmd, &[]) {
            Route::Fast(a) => a,
            other => panic!("expected Fast for `{cmd}`, got {other:?}"),
        }
    }

    #[test]
    fn cancel_five_phrasings() {
        for cmd in [
            "stop",
            "Cancel",
            "never mind",
            "Hey Mika abort",
            "halt please",
        ] {
            assert_eq!(route_command(cmd, &[]), Route::Cancel);
        }
    }

    #[test]
    fn chores_become_planner_steps() {
        assert_eq!(
            route_command("Hey Mika close all my recent apps", &[]),
            Route::Fast(Action::Recents)
        );
        assert_eq!(
            route_command("clear all notifications", &[]),
            Route::Model("open notifications then tap clear all".into())
        );
    }

    #[test]
    fn small_talk_is_spoken_not_acted() {
        for cmd in ["thank you", "Thanks", "hello"] {
            assert!(
                matches!(route_command(cmd, &[]), Route::Fast(Action::Speak { .. })),
                "{cmd}"
            );
        }
    }

    #[test]
    fn web_search_phrasings() {
        for cmd in [
            "search for best pizza near me",
            "Hey Mika search best pizza near me",
            "look up best pizza near me",
            "duckduckgo best pizza near me",
            "search the web for best pizza near me",
        ] {
            assert_eq!(
                route_command(cmd, &[]),
                Route::Fast(Action::WebSearch {
                    query: "best pizza near me".into()
                }),
                "{cmd}"
            );
        }
    }

    #[test]
    fn compound_open_goes_to_model() {
        for cmd in [
            "open settings and tap battery",
            "open youtube then search cats",
        ] {
            assert!(matches!(route_command(cmd, &[]), Route::Model(_)), "{cmd}");
        }
    }

    #[test]
    fn open_app_five_phrasings() {
        for cmd in [
            "open settings",
            "launch settings",
            "start settings",
            "Hey Mika please open Settings",
            "can you launch settings",
        ] {
            assert_eq!(
                fast(cmd),
                Action::OpenApp {
                    name: Some("settings".into()),
                    package: None
                }
            );
        }
    }

    #[test]
    fn back_five_phrasings() {
        for cmd in [
            "go back",
            "back",
            "navigate back",
            "previous screen",
            "please go back",
        ] {
            assert_eq!(fast(cmd), Action::Back);
        }
    }

    #[test]
    fn home_five_phrasings() {
        for cmd in [
            "go home",
            "home",
            "go to home",
            "home screen",
            "mika return home",
        ] {
            assert_eq!(fast(cmd), Action::Home);
        }
    }

    #[test]
    fn recents_five_phrasings() {
        for cmd in [
            "recent apps",
            "recents",
            "show recents",
            "open recents",
            "app switcher",
        ] {
            assert_eq!(fast(cmd), Action::Recents);
        }
    }

    #[test]
    fn notifications_five_phrasings() {
        for cmd in [
            "open notifications",
            "show notifications",
            "notifications",
            "pull down notifications",
            "check notifications",
        ] {
            assert_eq!(fast(cmd), Action::OpenNotifications);
        }
    }

    #[test]
    fn quick_settings_five_phrasings() {
        for cmd in [
            "quick settings",
            "open quick settings",
            "show quick settings",
            "pull down quick settings",
            "control center",
        ] {
            assert_eq!(fast(cmd), Action::OpenQuickSettings);
        }
    }

    #[test]
    fn toggles_five_phrasings() {
        assert_eq!(
            fast("turn on wifi"),
            Action::SetToggle {
                setting: Toggle::Wifi,
                on: Some(true),
                level: None
            }
        );
        assert_eq!(
            fast("turn wifi off"),
            Action::SetToggle {
                setting: Toggle::Wifi,
                on: Some(false),
                level: None
            }
        );
        assert_eq!(
            fast("enable bluetooth"),
            Action::SetToggle {
                setting: Toggle::Bluetooth,
                on: Some(true),
                level: None
            }
        );
        assert_eq!(
            fast("switch on the flashlight"),
            Action::SetToggle {
                setting: Toggle::Flashlight,
                on: Some(true),
                level: None
            }
        );
        assert_eq!(
            fast("disable do not disturb"),
            Action::SetToggle {
                setting: Toggle::Dnd,
                on: Some(false),
                level: None
            }
        );
        assert_eq!(
            fast("turn on airplane mode"),
            Action::SetToggle {
                setting: Toggle::Airplane,
                on: Some(true),
                level: None
            }
        );
    }

    #[test]
    fn brightness_five_phrasings() {
        for cmd in [
            "set brightness to 40",
            "set brightness to forty",
            "brightness 40%",
            "change brightness to 40",
            "set the brightness to 40",
        ] {
            assert_eq!(
                fast(cmd),
                Action::SetToggle {
                    setting: Toggle::Brightness,
                    on: None,
                    level: Some(40)
                }
            );
        }
    }

    #[test]
    fn scroll_five_phrasings() {
        assert_eq!(
            fast("scroll up"),
            Action::Scroll {
                direction: Direction::Up,
                id: None
            }
        );
        assert_eq!(
            fast("scroll down"),
            Action::Scroll {
                direction: Direction::Down,
                id: None
            }
        );
        assert_eq!(
            fast("swipe down"),
            Action::Scroll {
                direction: Direction::Down,
                id: None
            }
        );
        assert_eq!(
            fast("page up"),
            Action::Scroll {
                direction: Direction::Up,
                id: None
            }
        );
        assert_eq!(
            fast("scroll left"),
            Action::Scroll {
                direction: Direction::Left,
                id: None
            }
        );
    }

    #[test]
    fn screenshot_and_read_screen_five_phrasings() {
        for cmd in [
            "take a screenshot",
            "take screenshot",
            "screenshot",
            "capture screen",
            "save screenshot",
        ] {
            assert_eq!(fast(cmd), Action::TakeScreenshot);
        }
        for cmd in [
            "read screen",
            "read the screen",
            "read aloud",
            "what is on screen",
            "what's on screen",
        ] {
            assert_eq!(fast(cmd), Action::ReadScreen);
        }
    }

    #[test]
    fn unknown_command_routes_to_model() {
        assert_eq!(
            route_command("Send a message to Alice saying I will be late", &[]),
            Route::Model("send a message to alice saying i will be late".into())
        );
    }

    #[test]
    fn macro_alias_takes_precedence_over_fast_path() {
        assert_eq!(
            route_command("Study Mode", &[("study mode", "study-mode")]),
            Route::Macro("study-mode".into())
        );
    }
}
