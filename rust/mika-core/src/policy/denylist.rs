//! Default and user-configured package denylist (`docs/10-execution-loop.md` §7).

/// Packages that are always denylisted and cannot be removed by the user.
pub const LOCKED_DENYLIST: &[&str] = &["ai.mika.assistant", "com.android.settings.deviceadmin"];

/// Default denylisted banking, wallet, UPI, payment, and password-manager packages.
pub const DEFAULT_DENYLIST: &[&str] = &[
    // India UPI / wallets
    "com.google.android.apps.nbu.paisa.user",
    "com.phonepe.app",
    "net.one97.paytm",
    "in.org.npci.upiapp",
    "com.sbi.lotusintouch",
    "com.icicibank.pockets",
    "com.snapwork.hdfc",
    // Global wallets / banking
    "com.paypal.android.p2pmobile",
    "com.venmo",
    "com.squareup.cash",
    "com.chase.sig.android",
    "com.bankofamerica.cashpro",
    // Password managers
    "com.x8bit.bitwarden",
    "com.onepassword.android",
    "com.lastpass.lpandroid",
    "com.kunzisoft.keepass.free",
];

/// Returns true if `package` is blocked by locked, default, or user denylist.
pub fn is_denylisted(package: &str, user_denylist: &[String]) -> bool {
    if package.is_empty() {
        return false;
    }
    let pkg = package.trim();
    LOCKED_DENYLIST.contains(&pkg)
        || DEFAULT_DENYLIST.contains(&pkg)
        || user_denylist.iter().any(|p| p.trim() == pkg)
}

/// Returns true if `package` is a financial/banking/wallet app (used for `FinancialApp` confirmation).
pub fn is_financial_package(package: &str) -> bool {
    let lower = package.to_ascii_lowercase();
    DEFAULT_DENYLIST.iter().take(13).any(|p| *p == lower)
        || lower.contains("bank")
        || lower.contains("wallet")
        || lower.contains("upi")
        || lower.contains("pay")
}
