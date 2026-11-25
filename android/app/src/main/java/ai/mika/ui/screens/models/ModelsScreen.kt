package ai.mika.ui.screens.models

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
import ai.mika.engine.EngineSnapshotUi
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun ModelsScreen(snapshot: EngineSnapshotUi) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = stringResource(R.string.nav_models))
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            StatusChip(
                label = "Loaded ${snapshot.modelsLoaded}/${snapshot.modelsRequired} required",
                color = if (snapshot.modelsLoaded >= snapshot.modelsRequired) {
                    MikaTheme.colors.success
                } else {
                    MikaTheme.colors.warning
                },
            )
            listOf(
                "Whistle" to "Wake word & offline STT (required)",
                "Needle 3" to "On-device tool calling (required for Full mode)",
                "Mirage" to "Vision & OCR fallback (recommended)",
                "Laya" to "Candidate-ranking judge (optional)",
            ).forEach { (name, desc) ->
                MikaCard {
                    Text(text = name, color = MikaTheme.colors.textPrimary)
                    Spacer(modifier = Modifier.height(MikaSpacing.xs))
                    Text(text = desc, color = MikaTheme.colors.textSecondary)
                }
            }
        }
    }
}

