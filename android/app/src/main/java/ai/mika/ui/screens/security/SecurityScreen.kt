package ai.mika.ui.screens.security

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.device.PermissionStatus
import ai.mika.engine.ModeUi
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun SecurityScreen(
    mode: ModeUi,
    perms: PermissionStatus,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Security Center", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = "Operating mode", color = MikaTheme.colors.textSecondary)
                Spacer(modifier = Modifier.height(MikaSpacing.xs))
                StatusChip(label = mode.name, color = MikaTheme.colors.info)
            }
            MikaCard {
                Text(text = "Advanced Protection (AAPM)", color = MikaTheme.colors.textSecondary)
                Spacer(modifier = Modifier.height(MikaSpacing.xs))
                val aapmLabel = when (perms.aapmEnabled) {
                    true -> "Enabled"
                    false -> "Off"
                    null -> stringResource(R.string.status_unavailable)
                }
                Text(text = aapmLabel, color = MikaTheme.colors.textPrimary)
            }
            MikaCard {
                Text(text = "Accessibility Service", color = MikaTheme.colors.textSecondary)
                Spacer(modifier = Modifier.height(MikaSpacing.xs))
                StatusChip(
                    label = if (perms.a11yConnected) "Connected" else "Disconnected",
                    color = if (perms.a11yConnected) MikaTheme.colors.success else MikaTheme.colors.warning,
                )
            }
        }
    }
}

