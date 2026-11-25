package ai.mika.ui.nav

/**
 * Canonical 37 screen routes (`docs/18-ui-architecture-and-navigation.md`).
 */
object Routes {
    // Onboarding (S01-S10)
    const val SPLASH = "splash"
    const val ONBOARDING_WELCOME = "onboarding/welcome"
    const val ONBOARDING_PRIVACY = "onboarding/privacy"
    const val ONBOARDING_PERMISSIONS = "onboarding/permissions"
    const val ONBOARDING_MIC = "onboarding/mic"
    const val ONBOARDING_ACCESSIBILITY = "onboarding/accessibility"
    const val ONBOARDING_NOTIFICATIONS = "onboarding/notifications"
    const val ONBOARDING_BATTERY = "onboarding/battery"
    const val ONBOARDING_MODELS = "onboarding/models"
    const val ONBOARDING_COMPLETE = "onboarding/complete"

    // Core & Execution (S11-S17)
    const val HOME = "home"
    const val ASSISTANT = "assistant"
    const val ASSISTANT_LISTENING = "assistant/listening"
    const val ASSISTANT_PROCESSING = "assistant/processing"
    const val EXECUTION = "execution"
    const val CONFIRMATION = "confirmation/{requestId}"
    const val RESULT = "result/{taskId}"

    // Activity & Models (S18-S22)
    const val ACTIVITY = "activity"
    const val ACTIVITY_DETAIL = "activity/{taskId}"
    const val MODELS = "models"
    const val MODEL_DETAIL = "models/{modelId}"
    const val MODEL_INSTALL = "models/{modelId}/install"

    // Security (S23-S26)
    const val SECURITY = "security"
    const val SECURITY_PERMISSIONS = "security/permissions"
    const val SECURITY_DENYLIST = "security/denylist"
    const val SECURITY_CONFIRMATIONS = "security/confirmations"

    // Settings, Diagnostics, Macros, About (S27-S37)
    const val SETTINGS = "settings"
    const val SETTINGS_VOICE = "settings/voice"
    const val SETTINGS_AI = "settings/ai"
    const val SETTINGS_AUTOMATION = "settings/automation"
    const val SETTINGS_PRIVACY = "settings/privacy"
    const val SETTINGS_DIAGNOSTICS = "settings/diagnostics"
    const val SETTINGS_PERFORMANCE = "settings/performance"
    const val SETTINGS_MACROS = "settings/macros"
    const val SETTINGS_MACRO_EDITOR = "settings/macros/{macroId}"
    const val SETTINGS_ABOUT = "settings/about"
    const val SETTINGS_TROUBLESHOOTING = "settings/troubleshooting"

    val ALL_37: List<String> = listOf(
        SPLASH,
        ONBOARDING_WELCOME,
        ONBOARDING_PRIVACY,
        ONBOARDING_PERMISSIONS,
        ONBOARDING_MIC,
        ONBOARDING_ACCESSIBILITY,
        ONBOARDING_NOTIFICATIONS,
        ONBOARDING_BATTERY,
        ONBOARDING_MODELS,
        ONBOARDING_COMPLETE,
        HOME,
        ASSISTANT,
        ASSISTANT_LISTENING,
        ASSISTANT_PROCESSING,
        EXECUTION,
        CONFIRMATION,
        RESULT,
        ACTIVITY,
        ACTIVITY_DETAIL,
        MODELS,
        MODEL_DETAIL,
        MODEL_INSTALL,
        SECURITY,
        SECURITY_PERMISSIONS,
        SECURITY_DENYLIST,
        SECURITY_CONFIRMATIONS,
        SETTINGS,
        SETTINGS_VOICE,
        SETTINGS_AI,
        SETTINGS_AUTOMATION,
        SETTINGS_PRIVACY,
        SETTINGS_DIAGNOSTICS,
        SETTINGS_PERFORMANCE,
        SETTINGS_MACROS,
        SETTINGS_MACRO_EDITOR,
        SETTINGS_ABOUT,
        SETTINGS_TROUBLESHOOTING,
    )
}

