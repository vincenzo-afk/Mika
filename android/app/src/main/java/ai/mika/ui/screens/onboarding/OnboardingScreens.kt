package ai.mika.ui.screens.onboarding

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.device.PermissionStatus
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun WelcomeScreen(onNext: () -> Unit) {
    OnboardingFrame(
        title = stringResource(R.string.app_name),
        body = "Your private, on-device AI assistant. Everything runs locally on your phone.",
        primaryLabel = "Get started",
        onPrimary = onNext,
    )
}

@Composable
fun PrivacyIntroScreen(
    onNext: () -> Unit,
    onBack: () -> Unit,
) {
    OnboardingFrame(
        title = "Offline by design",
        body = "Mika has no internet permission in release builds. Audio and screenshots stay in memory; traces are redacted locally.",
        primaryLabel = "Continue",
        onPrimary = onNext,
        onBack = onBack,
    )
}

@Composable
fun PermissionCenterScreen(
    status: PermissionStatus,
    onRequestMic: () -> Unit,
    onOpenAccessibility: () -> Unit,
    onOpenNotifications: () -> Unit,
    onContinue: () -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Permissions", onBack = onBack)
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            PermissionRow(
                title = "Microphone",
                why = "Wake word & offline voice commands",
                granted = status.micGranted,
                onAction = onRequestMic,
            )
            PermissionRow(
                title = "Accessibility",
                why = "Read on-screen elements and perform actions you request",
                granted = status.a11yConnected,
                onAction = onOpenAccessibility,
            )
            PermissionRow(
                title = "Notifications",
                why = "Persistent indicator with Stop button",
                granted = status.notificationsGranted,
                onAction = onOpenNotifications,
            )
        }
        Button(
            onClick = onContinue,
            modifier = Modifier
                .fillMaxWidth()
                .padding(MikaSpacing.screenPadding)
                .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
        ) {
            Text(text = "Continue")
        }
    }
}

@Composable
fun SetupCompleteScreen(onFinish: () -> Unit) {
    OnboardingFrame(
        title = "Ready",
        body = "Mika is configured. Tap the mic anytime or say \"Hey Mika\" when wake word is enabled.",
        primaryLabel = "Open Home",
        onPrimary = onFinish,
    )
}

@Composable
private fun PermissionRow(
    title: String,
    why: String,
    granted: Boolean,
    onAction: () -> Unit,
) {
    MikaCard {
        Text(
            text = title,
            style = MaterialTheme.typography.titleMedium,
            color = MikaTheme.colors.textPrimary,
        )
        Spacer(modifier = Modifier.height(MikaSpacing.xs))
        Text(text = why, color = MikaTheme.colors.textSecondary)
        Spacer(modifier = Modifier.height(MikaSpacing.sm))
        StatusChip(
            label = if (granted) "Granted" else "Needed",
            color = if (granted) MikaTheme.colors.success else MikaTheme.colors.warning,
        )
        if (!granted) {
            Spacer(modifier = Modifier.height(MikaSpacing.sm))
            OutlinedButton(
                onClick = onAction,
                modifier = Modifier.defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Grant")
            }
        }
    }
}

@Composable
private fun OnboardingFrame(
    title: String,
    body: String,
    primaryLabel: String,
    onPrimary: () -> Unit,
    onBack: (() -> Unit)? = null,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = title, onBack = onBack)
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.Center,
        ) {
            MikaCard {
                Text(
                    text = body,
                    style = MaterialTheme.typography.bodyLarge,
                    color = MikaTheme.colors.textPrimary,
                )
            }
        }
        Button(
            onClick = onPrimary,
            modifier = Modifier
                .fillMaxWidth()
                .padding(MikaSpacing.screenPadding)
                .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
        ) {
            Text(text = primaryLabel)
        }
    }
}

