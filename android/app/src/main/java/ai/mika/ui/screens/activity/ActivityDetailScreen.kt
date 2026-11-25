package ai.mika.ui.screens.activity

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ai.mika.engine.TaskUi
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.components.StepRow
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun ActivityDetailScreen(
    taskId: String,
    task: TaskUi?,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = task?.command ?: taskId, onBack = onBack)
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            if (task == null) {
                MikaCard {
                    Text(
                        text = "Trace not found for $taskId.",
                        color = MikaTheme.colors.textSecondary,
                    )
                }
            } else {
                StatusChip(
                    label = task.result?.outcome?.name ?: "Active",
                    color = MikaTheme.colors.info,
                )
                MikaCard {
                    Text(
                        text = "Steps (${task.steps.size})",
                        color = MikaTheme.colors.textSecondary,
                    )
                    Spacer(modifier = Modifier.height(MikaSpacing.sm))
                    LazyColumn(verticalArrangement = Arrangement.spacedBy(MikaSpacing.xs)) {
                        items(task.steps, key = { it.index }) { step ->
                            StepRow(step = step)
                        }
                    }
                }
            }
        }
    }
}

