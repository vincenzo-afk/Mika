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
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.engine.TaskUi
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun ActivityScreen(tasks: List<TaskUi>) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = stringResource(R.string.nav_activity))
        if (tasks.isEmpty()) {
            Column(modifier = Modifier.padding(MikaSpacing.screenPadding)) {
                MikaCard {
                    Text(
                        text = "No tasks recorded yet.",
                        color = MikaTheme.colors.textSecondary,
                    )
                }
            }
        } else {
            LazyColumn(
                modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
                verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
            ) {
                items(tasks, key = { it.taskId }) { task ->
                    MikaCard {
                        Text(text = task.command, color = MikaTheme.colors.textPrimary)
                        Spacer(modifier = Modifier.height(MikaSpacing.xs))
                        StatusChip(
                            label = task.result?.outcome?.name ?: "In progress",
                            color = MikaTheme.colors.info,
                        )
                    }
                }
            }
        }
    }
}

