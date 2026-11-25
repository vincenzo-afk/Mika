package ai.mika.ui.screens.execution

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ai.mika.engine.OutcomeUi
import ai.mika.engine.TaskUi
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun ResultScreen(
    task: TaskUi?,
    onDone: () -> Unit,
) {
    val result = task?.result
    val chipColor = when (result?.outcome) {
        OutcomeUi.Completed -> MikaTheme.colors.success
        OutcomeUi.Failed -> MikaTheme.colors.error
        OutcomeUi.Cancelled, null -> MikaTheme.colors.textSecondary
    }

    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = task?.command ?: "Result", onBack = onDone)
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.lg),
        ) {
            StatusChip(
                label = result?.outcome?.name ?: "Finished",
                color = chipColor,
            )
            MikaCard {
                Text(
                    text = result?.summary ?: "No details",
                    color = MikaTheme.colors.textPrimary,
                )
                if (result?.failureCode != null) {
                    Spacer(modifier = Modifier.height(MikaSpacing.sm))
                    Text(
                        text = "Error code: E${result.failureCode}",
                        color = MikaTheme.colors.error,
                    )
                }
            }
            Spacer(modifier = Modifier.weight(1f))
            Button(
                onClick = onDone,
                modifier = Modifier
                    .fillMaxWidth()
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Done")
            }
        }
    }
}

