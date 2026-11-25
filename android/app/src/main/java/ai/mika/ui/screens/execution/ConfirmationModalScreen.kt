package ai.mika.ui.screens.execution

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ai.mika.engine.ConfirmationUi
import ai.mika.ui.components.ConfirmCard
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

/**
 * S16 Confirmation modal screen (`docs/18`, `docs/20`).
 * System Back is locked to Reject per `T3.5` acceptance criteria.
 */
@Composable
fun ConfirmationModalScreen(
    confirmation: ConfirmationUi?,
    onApprove: (Long) -> Unit,
    onReject: (Long) -> Unit,
    onDismiss: () -> Unit,
) {
    BackHandler(enabled = confirmation != null) {
        confirmation?.let { onReject(it.requestId) }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Confirm Action")
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.Center,
        ) {
            if (confirmation == null) {
                MikaCard {
                    Text(
                        text = "No pending confirmation.",
                        color = MikaTheme.colors.textSecondary,
                    )
                }
                onDismiss()
            } else {
                ConfirmCard(
                    confirmation = confirmation,
                    onApprove = { onApprove(confirmation.requestId) },
                    onReject = { onReject(confirmation.requestId) },
                )
            }
        }
    }
}

