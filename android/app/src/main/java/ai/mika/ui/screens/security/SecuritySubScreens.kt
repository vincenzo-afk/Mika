package ai.mika.ui.screens.security

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import ai.mika.device.PermissionStatus
import ai.mika.engine.ConfirmCategoryUi
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun PermissionDetailsScreen(
    perms: PermissionStatus,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Permissions & Protection", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = "Android Advanced Protection (AAPM)", color = MikaTheme.colors.textPrimary)
                Spacer(modifier = Modifier.height(MikaSpacing.xs))
                Text(
                    text = "When AAPM is active, Android may restrict AccessibilityService automation. Mika automatically switches to Deterministic or VoiceOnly mode.",
                    color = MikaTheme.colors.textSecondary,
                )
                Spacer(modifier = Modifier.height(MikaSpacing.sm))
                StatusChip(
                    label = when (perms.aapmEnabled) {
                        true -> "AAPM Enabled"
                        false -> "AAPM Off"
                        null -> "Unavailable"
                    },
                    color = MikaTheme.colors.info,
                )
            }
        }
    }
}

@Composable
fun DenylistScreen(
    lockedPackages: List<String>,
    defaultPackages: List<String>,
    userPackages: List<String>,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "App Denylist", onBack = onBack)
        LazyColumn(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.sm),
        ) {
            items(lockedPackages) { pkg ->
                MikaCard {
                    Text(text = pkg, color = MikaTheme.colors.textPrimary)
                    Text(text = "Locked (always restricted)", color = MikaTheme.colors.warning)
                }
            }
            items(defaultPackages + userPackages) { pkg ->
                MikaCard {
                    Text(text = pkg, color = MikaTheme.colors.textPrimary)
                }
            }
        }
    }
}

@Composable
fun ConfirmationPrefsScreen(
    prefs: Map<ConfirmCategoryUi, Boolean>,
    locked: Set<ConfirmCategoryUi>,
    onToggle: (ConfirmCategoryUi, Boolean) -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Confirmations", onBack = onBack)
        LazyColumn(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.sm),
        ) {
            items(ConfirmCategoryUi.entries) { cat ->
                val isLocked = cat in locked
                val enabled = if (isLocked) true else (prefs[cat] ?: true)
                MikaCard {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(text = cat.name, color = MikaTheme.colors.textPrimary)
                            if (isLocked) {
                                Text(text = "Locked ON for safety", color = MikaTheme.colors.warning)
                            }
                        }
                        Switch(
                            checked = enabled,
                            onCheckedChange = { onToggle(cat, it) },
                            enabled = !isLocked,
                        )
                    }
                }
            }
        }
    }
}

