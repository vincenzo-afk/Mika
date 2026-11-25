package ai.mika.ui.screens.assistant

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.engine.EngineSnapshotUi
import ai.mika.engine.EngineStateUi
import ai.mika.ui.components.MicButton
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaOrb
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StepRow
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun AssistantScreen(
    snapshot: EngineSnapshotUi,
    onSubmitText: (String) -> Unit,
    onToggleMic: () -> Unit,
) {
    var input by rememberSaveable { mutableStateOf("") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(bottom = MikaSpacing.lg),
    ) {
        MikaTopBar(title = stringResource(R.string.nav_assistant))

        Column(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .padding(horizontal = MikaSpacing.screenPadding),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.lg),
        ) {
            MikaOrb(state = snapshot.state, inputLevel = snapshot.inputLevel)

            snapshot.task?.let { task ->
                MikaCard {
                    Text(
                        text = task.command,
                        color = MikaTheme.colors.textPrimary,
                    )
                    Spacer(modifier = Modifier.height(MikaSpacing.sm))
                    task.steps.forEach { step ->
                        StepRow(step = step)
                    }
                    if (task.plannedTotal == null && snapshot.state !in setOf(
                            EngineStateUi.Completed,
                            EngineStateUi.Failed,
                            EngineStateUi.Cancelled,
                        )
                    ) {
                        Spacer(modifier = Modifier.height(MikaSpacing.xs))
                        Text(
                            text = stringResource(R.string.next_step_after_observe),
                            color = MikaTheme.colors.textSecondary,
                        )
                    }
                }
            }
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                modifier = Modifier.weight(1f),
                singleLine = true,
            )
            Spacer(modifier = Modifier.width(MikaSpacing.sm))
            Button(
                onClick = {
                    val trimmed = input.trim()
                    if (trimmed.isNotEmpty()) {
                        onSubmitText(trimmed)
                        input = ""
                    }
                },
                modifier = Modifier.defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Send")
            }
            Spacer(modifier = Modifier.width(MikaSpacing.sm))
            MicButton(
                listening = snapshot.micActive,
                onClick = onToggleMic,
            )
        }
    }
}

