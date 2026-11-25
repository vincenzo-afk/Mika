package ai.mika.ui.screens.onboarding

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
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
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.ui.components.LoadingState
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun SplashScreen(
    onboardingComplete: Boolean,
    onNavigateHome: () -> Unit,
    onNavigateWelcome: () -> Unit,
) {
    LaunchedEffect(onboardingComplete) {
        if (onboardingComplete) onNavigateHome() else onNavigateWelcome()
    }
    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = stringResource(R.string.app_name),
                style = MaterialTheme.typography.displaySmall,
                color = MikaTheme.colors.accent,
            )
            Spacer(modifier = Modifier.height(MikaSpacing.lg))
            LoadingState()
        }
    }
}

@Composable
fun OnboardingStepScreen(
    title: String,
    rationale: String,
    granted: Boolean,
    primaryLabel: String,
    onPrimary: () -> Unit,
    onNext: () -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = title, onBack = onBack)
        Column(
            modifier = Modifier
                .weight(1f)
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = rationale, color = MikaTheme.colors.textPrimary)
                Spacer(modifier = Modifier.height(MikaSpacing.sm))
                StatusChip(
                    label = if (granted) "Granted" else "Needed",
                    color = if (granted) MikaTheme.colors.success else MikaTheme.colors.warning,
                )
            }
            if (!granted) {
                OutlinedButton(
                    onClick = onPrimary,
                    modifier = Modifier
                        .fillMaxWidth()
                        .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
                ) {
                    Text(text = primaryLabel)
                }
            }
        }
        Button(
            onClick = onNext,
            modifier = Modifier
                .fillMaxWidth()
                .padding(MikaSpacing.screenPadding)
                .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
        ) {
            Text(text = "Continue")
        }
    }
}

