//! Sensitive action classification (`docs/10-execution-loop.md` §7).

use mika_actions::{Action, Toggle};

use crate::policy::denylist::is_financial_package;
use crate::state::ConfirmCategory;

const PAYMENT_KEYWORDS: &[&str] = &[
    "pay",
    "buy",
    "purchase",
    "checkout",
    "place order",
    "confirm payment",
    "transfer",
    "send money",
    "upi",
];

const PASSWORD_KEYWORDS: &[&str] = &[
    "change password",
    "set password",
    "reset pin",
    "password",
    "passcode",
];

const UNINSTALL_KEYWORDS: &[&str] = &["uninstall", "remove app"];

const PERMISSION_KEYWORDS: &[&str] = &[
    "allow",
    "grant",
    "enable accessibility",
    "device admin",
    "always allow",
];

const DELETE_KEYWORDS: &[&str] = &[
    "delete",
    "remove",
    "erase",
    "clear data",
    "factory reset",
    "format",
];

const PUBLIC_POST_KEYWORDS: &[&str] = &["post", "publish", "tweet", "share publicly", "go live"];

const SEND_KEYWORDS: &[&str] = &["send", "reply", "email send", "submit"];

/// Detects whether `action` + `target_label` + `target_package` falls into a sensitive category.
pub fn detect(
    action: &Action,
    target_label: Option<&str>,
    target_package: &str,
    target_is_password: bool,
) -> Option<ConfirmCategory> {
    if target_is_password {
        return Some(ConfirmCategory::Password);
    }

    if is_financial_package(target_package) {
        return Some(ConfirmCategory::FinancialApp);
    }

    if matches!(
        action,
        Action::SetToggle {
            setting: Toggle::Airplane,
            ..
        }
    ) {
        return Some(ConfirmCategory::Permission);
    }

    let label_lower = target_label.unwrap_or("").to_ascii_lowercase();
    let has_any = |kws: &[&str]| kws.iter().any(|kw| label_lower.contains(kw));

    if has_any(PAYMENT_KEYWORDS) {
        return Some(ConfirmCategory::Payment);
    }
    if has_any(PASSWORD_KEYWORDS) {
        return Some(ConfirmCategory::Password);
    }
    if has_any(UNINSTALL_KEYWORDS) {
        return Some(ConfirmCategory::Uninstall);
    }
    if has_any(PERMISSION_KEYWORDS) {
        return Some(ConfirmCategory::Permission);
    }
    if has_any(DELETE_KEYWORDS) {
        return Some(ConfirmCategory::Delete);
    }
    if has_any(PUBLIC_POST_KEYWORDS) {
        return Some(ConfirmCategory::PublicPost);
    }
    if matches!(action, Action::TypeText { submit: true, .. }) || has_any(SEND_KEYWORDS) {
        return Some(ConfirmCategory::Send);
    }

    None
}
