package ai.mika.ui.screens.models

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun ModelDetailScreen(
    modelId: String,
    onInstallClick: () -> Unit,
    onVerifyClick: () -> Unit,
    onRemoveClick: () -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = modelId, onBack = onBack)
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = "Model ID: $modelId", color = MikaTheme.colors.textPrimary)
                Spacer(modifier = Modifier.height(MikaSpacing.xs))
                StatusChip(label = "SHA-256 verified on import", color = MikaTheme.colors.info)
            }
            Button(
                onClick = onInstallClick,
                modifier = Modifier
                    .fillMaxWidth()
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Import model file")
            }
            OutlinedButton(
                onClick = onVerifyClick,
                modifier = Modifier
                    .fillMaxWidth()
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Verify checksum")
            }
            OutlinedButton(
                onClick = onRemoveClick,
                modifier = Modifier
                    .fillMaxWidth()
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Remove model", color = MikaTheme.colors.error)
            }
        }
    }
}

@Composable
fun ModelInstallScreen(
    modelId: String,
    onPickFile: () -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Install $modelId", onBack = onBack)
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(
                    text = "Select the model file from device storage. Mika computes SHA-256 and verifies against manifest.json before installing.",
                    color = MikaTheme.colors.textSecondary,
                )
            }
            Button(
                onClick = onPickFile,
                modifier = Modifier
                    .fillMaxWidth()
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Choose file")
            }
        }
    }
}

