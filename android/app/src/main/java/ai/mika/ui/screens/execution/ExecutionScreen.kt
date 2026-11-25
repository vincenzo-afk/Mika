package ai.mika.ui.screens.execution

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.engine.EngineSnapshotUi
import ai.mika.ui.components.ConfirmCard
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.components.StepRow
import ai.mika.ui.components.StopButton
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun ExecutionScreen(
    snapshot: EngineSnapshotUi,
    onStop: () -> Unit,
    onApprove: (Long) -> Unit,
    onReject: (Long) -> Unit,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(
            title = snapshot.task?.command ?: snapshot.state.name,
            onBack = onBack,
        )

        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.lg),
        ) {
            StatusChip(
                label = snapshot.state.name,
                color = MikaTheme.colors.accent,
            )

            snapshot.confirmation?.let { conf ->
                ConfirmCard(
                    confirmation = conf,
                    onApprove = { onApprove(conf.requestId) },
                    onReject = { onReject(conf.requestId) },
                )
            }

            val steps = snapshot.task?.steps.orEmpty()
            MikaCard(modifier = Modifier.weight(1f)) {
                LazyColumn(verticalArrangement = Arrangement.spacedBy(MikaSpacing.xs)) {
                    items(steps, key = { it.index }) { step ->
                        StepRow(step = step)
                    }
                }
                if (snapshot.task?.plannedTotal == null) {
                    Spacer(modifier = Modifier.height(MikaSpacing.sm))
                    Text(
                        text = stringResource(R.string.next_step_after_observe),
                        color = MikaTheme.colors.textSecondary,
                    )
                }
            }

            StopButton(
                onStop = onStop,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = MikaSpacing.lg),
            )
        }
    }
}

