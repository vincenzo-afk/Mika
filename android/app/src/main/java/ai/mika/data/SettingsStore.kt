package ai.mika.data

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

private val Context.dataStore: DataStore<Preferences> by preferencesDataStore(name = "mika_settings")

data class SettingsState(
    val onboardingComplete: Boolean = false,
    val wakeEnabled: Boolean = true,
    val wakeSensitivity: Float = 0.5f,
    val spokenResponses: Boolean = true,
    val earcon: Boolean = true,
    val visionMode: String = "auto",
    val judgeEnabled: Boolean = false,
    val backendPref: String = "auto",
    val maxSteps: Int = 15,
    val stepTimeoutMs: Int = 8000,
    val taskTimeoutMs: Int = 90000,
    val loopDetection: Boolean = true,
    val traceEnabled: Boolean = true,
    val traceRetentionDays: Int = 30,
    val redactText: Boolean = true,
)

@Singleton
class SettingsStore @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    val state: Flow<SettingsState> = context.dataStore.data.map { prefs ->
        SettingsState(
            onboardingComplete = prefs[KEY_ONBOARDING_COMPLETE] ?: false,
            wakeEnabled = prefs[KEY_WAKE_ENABLED] ?: true,
            wakeSensitivity = prefs[KEY_WAKE_SENSITIVITY] ?: 0.5f,
            spokenResponses = prefs[KEY_SPOKEN_RESPONSES] ?: true,
            earcon = prefs[KEY_EARCON] ?: true,
            visionMode = prefs[KEY_VISION_MODE] ?: "auto",
            judgeEnabled = prefs[KEY_JUDGE_ENABLED] ?: false,
            backendPref = prefs[KEY_BACKEND_PREF] ?: "auto",
            maxSteps = prefs[KEY_MAX_STEPS] ?: 15,
            stepTimeoutMs = prefs[KEY_STEP_TIMEOUT_MS] ?: 8000,
            taskTimeoutMs = prefs[KEY_TASK_TIMEOUT_MS] ?: 90000,
            loopDetection = prefs[KEY_LOOP_DETECTION] ?: true,
            traceEnabled = prefs[KEY_TRACE_ENABLED] ?: true,
            traceRetentionDays = prefs[KEY_TRACE_RETENTION_DAYS] ?: 30,
            redactText = prefs[KEY_REDACT_TEXT] ?: true,
        )
    }

    suspend fun setOnboardingComplete(complete: Boolean) {
        context.dataStore.edit { it[KEY_ONBOARDING_COMPLETE] = complete }
    }

    suspend fun setWakeEnabled(enabled: Boolean) {
        context.dataStore.edit { it[KEY_WAKE_ENABLED] = enabled }
    }

    suspend fun setSpokenResponses(enabled: Boolean) {
        context.dataStore.edit { it[KEY_SPOKEN_RESPONSES] = enabled }
    }

    suspend fun setRedactText(enabled: Boolean) {
        context.dataStore.edit { it[KEY_REDACT_TEXT] = enabled }
    }

    companion object {
        private val KEY_ONBOARDING_COMPLETE = booleanPreferencesKey("onboarding_complete")
        private val KEY_WAKE_ENABLED = booleanPreferencesKey("wake_enabled")
        private val KEY_WAKE_SENSITIVITY = floatPreferencesKey("wake_sensitivity")
        private val KEY_SPOKEN_RESPONSES = booleanPreferencesKey("spoken_responses")
        private val KEY_EARCON = booleanPreferencesKey("earcon")
        private val KEY_VISION_MODE = stringPreferencesKey("vision_mode")
        private val KEY_JUDGE_ENABLED = booleanPreferencesKey("judge_enabled")
        private val KEY_BACKEND_PREF = stringPreferencesKey("backend_pref")
        private val KEY_MAX_STEPS = intPreferencesKey("max_steps")
        private val KEY_STEP_TIMEOUT_MS = intPreferencesKey("step_timeout_ms")
        private val KEY_TASK_TIMEOUT_MS = intPreferencesKey("task_timeout_ms")
        private val KEY_LOOP_DETECTION = booleanPreferencesKey("loop_detection")
        private val KEY_TRACE_ENABLED = booleanPreferencesKey("trace_enabled")
        private val KEY_TRACE_RETENTION_DAYS = intPreferencesKey("trace_retention_days")
        private val KEY_REDACT_TEXT = booleanPreferencesKey("redact_text")
    }
}

