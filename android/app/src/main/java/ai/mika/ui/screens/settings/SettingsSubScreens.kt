package ai.mika.ui.screens.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import ai.mika.data.SettingsState
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun VoiceSettingsScreen(
    state: SettingsState,
    onWakeChanged: (Boolean) -> Unit,
    onSpokenChanged: (Boolean) -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Voice & Audio", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            SwitchCard("Wake word (\"Hey Mika\")", state.wakeEnabled, onWakeChanged)
            SwitchCard("Spoken responses (TTS)", state.spokenResponses, onSpokenChanged)
        }
    }
}

@Composable
fun AiSettingsScreen(
    state: SettingsState,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "AI & Models", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            InfoCard("Vision mode", state.visionMode)
            InfoCard("Compute backend", state.backendPref)
            InfoCard("Candidate judge (Laya)", if (state.judgeEnabled) "Enabled" else "Off")
        }
    }
}

@Composable
fun AutomationSettingsScreen(
    state: SettingsState,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Automation & Limits", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            InfoCard("Max steps per task", state.maxSteps.toString())
            InfoCard("Step timeout", "${state.stepTimeoutMs} ms")
            InfoCard("Task timeout", "${state.taskTimeoutMs} ms")
            InfoCard("Loop detection", if (state.loopDetection) "On" else "Off")
        }
    }
}

@Composable
fun PrivacySettingsScreen(
    state: SettingsState,
    onRedactChanged: (Boolean) -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Privacy & Traces", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            SwitchCard("Redact sensitive text & OTPs", state.redactText, onRedactChanged)
            InfoCard("Trace retention", "${state.traceRetentionDays} days")
        }
    }
}

@Composable
private fun SwitchCard(
    title: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    MikaCard {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text = title, color = MikaTheme.colors.textPrimary)
            Switch(checked = checked, onCheckedChange = onCheckedChange)
        }
    }
}

@Composable
private fun InfoCard(
    title: String,
    value: String,
) {
    MikaCard {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text = title, color = MikaTheme.colors.textPrimary)
            Text(text = value, color = MikaTheme.colors.textSecondary)
        }
    }
}

