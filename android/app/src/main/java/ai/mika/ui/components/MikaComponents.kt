package ai.mika.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import ai.mika.R
import ai.mika.engine.ConfirmationUi
import ai.mika.engine.EngineStateUi
import ai.mika.engine.StepStatusUi
import ai.mika.engine.StepUi
import ai.mika.ui.nav.Routes
import ai.mika.ui.theme.MikaShapes
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun MikaTopBar(
    title: String,
    onBack: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = MikaSpacing.screenPadding, vertical = MikaSpacing.md),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onBack != null) {
            val backCd = stringResource(R.string.back_button_cd)
            IconButton(
                onClick = onBack,
                modifier = Modifier
                    .defaultMinSize(MikaSpacing.touchTargetMin, MikaSpacing.touchTargetMin)
                    .semantics { contentDescription = backCd },
            ) {
                Text(text = "<", color = MikaTheme.colors.textPrimary)
            }
            Spacer(modifier = Modifier.width(MikaSpacing.sm))
        }
        Text(
            text = title,
            style = MaterialTheme.typography.headlineSmall,
            color = MikaTheme.colors.textPrimary,
        )
    }
}

@Composable
fun MikaBottomBar(
    currentRoute: String?,
    onNavigate: (String) -> Unit,
) {
    val items = listOf(
        Routes.HOME to stringResource(R.string.nav_home),
        Routes.ASSISTANT to stringResource(R.string.nav_assistant),
        Routes.ACTIVITY to stringResource(R.string.nav_activity),
        Routes.MODELS to stringResource(R.string.nav_models),
        Routes.SETTINGS to stringResource(R.string.nav_settings),
    )
    NavigationBar(
        containerColor = MikaTheme.colors.surface,
        contentColor = MikaTheme.colors.textPrimary,
    ) {
        items.forEach { (route, label) ->
            val selected = currentRoute == route
            NavigationBarItem(
                selected = selected,
                onClick = { onNavigate(route) },
                icon = {
                    Box(
                        modifier = Modifier
                            .size(10.dp)
                            .clip(CircleShape)
                            .background(if (selected) MikaTheme.colors.accent else MikaTheme.colors.textDisabled),
                    )
                },
                label = { Text(text = label) },
            )
        }
    }
}

@Composable
fun MikaCard(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = MikaShapes.card,
        color = MikaTheme.colors.surface,
        border = BorderStroke(1.dp, MikaTheme.colors.border),
    ) {
        Column(
            modifier = Modifier.padding(MikaSpacing.lg),
            content = content,
        )
    }
}

@Composable
fun StatusChip(
    label: String,
    color: Color,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier = modifier
            .clip(MikaShapes.pill)
            .background(MikaTheme.colors.surfaceElevated)
            .border(1.dp, MikaTheme.colors.border, MikaShapes.pill)
            .padding(horizontal = MikaSpacing.md, vertical = MikaSpacing.xs)
            .semantics { liveRegion = LiveRegionMode.Polite },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(8.dp)
                .clip(CircleShape)
                .background(color),
        )
        Spacer(modifier = Modifier.width(MikaSpacing.sm))
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            color = MikaTheme.colors.textPrimary,
        )
    }
}

@Composable
fun MikaOrb(
    state: EngineStateUi,
    inputLevel: Float?,
    modifier: Modifier = Modifier,
) {
    val ringColor = when (state) {
        EngineStateUi.Idle -> MikaTheme.colors.accent.copy(alpha = 0.5f)
        EngineStateUi.WakeDetected, EngineStateUi.Listening -> MikaTheme.colors.accent
        EngineStateUi.Transcribing,
        EngineStateUi.Understanding,
        EngineStateUi.Planning,
        EngineStateUi.Observing,
        EngineStateUi.Verifying,
        -> MikaTheme.colors.info
        EngineStateUi.Executing -> MikaTheme.colors.accent
        EngineStateUi.AwaitingConfirmation -> MikaTheme.colors.warning
        EngineStateUi.Failed -> MikaTheme.colors.error
        EngineStateUi.Completed -> MikaTheme.colors.success
        EngineStateUi.Cancelled -> MikaTheme.colors.textSecondary
    }

    val scaleBoost = if (state == EngineStateUi.Listening && inputLevel != null) {
        (inputLevel.coerceIn(0f, 1f) * 24f).dp
    } else {
        0.dp
    }

    Box(
        modifier = modifier
            .size(140.dp + scaleBoost)
            .clip(CircleShape)
            .background(MikaTheme.colors.surfaceElevated)
            .border(3.dp, ringColor, CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = state.name,
            style = MaterialTheme.typography.labelMedium,
            color = MikaTheme.colors.textPrimary,
        )
    }
}

@Composable
fun MicButton(
    listening: Boolean,
    enabled: Boolean = true,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val cd = stringResource(R.string.mic_button_cd)
    Button(
        onClick = onClick,
        enabled = enabled,
        shape = CircleShape,
        colors = ButtonDefaults.buttonColors(
            containerColor = if (listening) MikaTheme.colors.error else MikaTheme.colors.accent,
            contentColor = MikaTheme.colors.onAccent,
        ),
        modifier = modifier
            .size(72.dp)
            .semantics { contentDescription = cd },
    ) {
        Text(text = if (listening) stringResource(R.string.stop_action) else "Mic")
    }
}

@Composable
fun StopButton(
    onStop: () -> Unit,
    modifier: Modifier = Modifier,
) {
    OutlinedButton(
        onClick = onStop,
        shape = MikaShapes.pill,
        border = BorderStroke(1.dp, MikaTheme.colors.error),
        colors = ButtonDefaults.outlinedButtonColors(contentColor = MikaTheme.colors.error),
        modifier = modifier.defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
    ) {
        Text(text = stringResource(R.string.stop_action))
    }
}

@Composable
fun StepRow(step: StepUi) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = MikaSpacing.xs),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        val statusText = when (step.status) {
            StepStatusUi.Pending -> "[ ]"
            StepStatusUi.InProgress -> "[..]"
            StepStatusUi.Done -> "[OK]"
            StepStatusUi.Failed -> "[X]"
            StepStatusUi.WaitingUser -> "[?]"
            StepStatusUi.Skipped -> "[-]"
        }
        Text(
            text = statusText,
            style = MaterialTheme.typography.labelMedium,
            color = MikaTheme.colors.textSecondary,
        )
        Spacer(modifier = Modifier.width(MikaSpacing.sm))
        Text(
            text = step.title,
            style = MaterialTheme.typography.bodyMedium,
            color = MikaTheme.colors.textPrimary,
            modifier = Modifier.weight(1f),
        )
        if (step.durationMs != null) {
            Text(
                text = "${step.durationMs}ms",
                style = MaterialTheme.typography.labelMedium,
                color = MikaTheme.colors.textSecondary,
            )
        }
    }
}

@Composable
fun ConfirmCard(
    confirmation: ConfirmationUi,
    onApprove: () -> Unit,
    onReject: () -> Unit,
    modifier: Modifier = Modifier,
) {
    MikaCard(
        modifier = modifier.semantics { liveRegion = LiveRegionMode.Assertive },
    ) {
        Text(
            text = stringResource(R.string.confirm_title),
            style = MaterialTheme.typography.titleMedium,
            color = MikaTheme.colors.warning,
        )
        Spacer(modifier = Modifier.height(MikaSpacing.sm))
        Text(
            text = confirmation.actionText,
            style = MaterialTheme.typography.bodyLarge,
            color = MikaTheme.colors.textPrimary,
        )
        Text(
            text = confirmation.targetApp,
            style = MaterialTheme.typography.bodyMedium,
            color = MikaTheme.colors.textSecondary,
        )
        if (!confirmation.content.isNullOrBlank()) {
            Spacer(modifier = Modifier.height(MikaSpacing.sm))
            Text(
                text = confirmation.content,
                style = MaterialTheme.typography.bodyMedium,
                color = MikaTheme.colors.textPrimary,
            )
        }
        Spacer(modifier = Modifier.height(MikaSpacing.lg))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            OutlinedButton(
                onClick = onReject,
                modifier = Modifier
                    .weight(1f)
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = stringResource(R.string.reject_action))
            }
            Button(
                onClick = onApprove,
                colors = ButtonDefaults.buttonColors(
                    containerColor = MikaTheme.colors.accent,
                    contentColor = MikaTheme.colors.onAccent,
                ),
                modifier = Modifier
                    .weight(1f)
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = stringResource(R.string.approve_action))
            }
        }
    }
}

@Composable
fun MetricTile(
    label: String,
    value: String?,
    unit: String = "",
    modifier: Modifier = Modifier,
) {
    MikaCard(modifier = modifier) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            color = MikaTheme.colors.textSecondary,
        )
        Spacer(modifier = Modifier.height(MikaSpacing.xs))
        Text(
            text = if (value != null) "$value$unit" else stringResource(R.string.status_unavailable),
            style = MaterialTheme.typography.titleMedium,
            color = if (value != null) MikaTheme.colors.textPrimary else MikaTheme.colors.textDisabled,
        )
    }
}

@Composable
fun LoadingState(modifier: Modifier = Modifier) {
    Box(
        modifier = modifier.fillMaxWidth(),
        contentAlignment = Alignment.Center,
    ) {
        CircularProgressIndicator(color = MikaTheme.colors.accent)
    }
}

