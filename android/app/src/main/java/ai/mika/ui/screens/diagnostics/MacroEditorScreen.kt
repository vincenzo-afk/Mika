package ai.mika.ui.screens.diagnostics

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun MacroEditorScreen(
    macroId: String,
    onSave: (String) -> Unit,
    onBack: () -> Unit,
) {
    var jsonText by rememberSaveable { mutableStateOf("") }

    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(
            title = if (macroId == "new") "New Macro" else "Edit $macroId",
            onBack = onBack,
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            Text(
                text = "Paste or edit macro JSON (validated by Rust MacroEngine).",
                color = MikaTheme.colors.textSecondary,
            )
            OutlinedTextField(
                value = jsonText,
                onValueChange = { jsonText = it },
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth(),
            )
            Button(
                onClick = { onSave(jsonText) },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(bottom = MikaSpacing.lg)
                    .defaultMinSize(minHeight = MikaSpacing.touchTargetMin),
            ) {
                Text(text = "Validate & Save")
            }
        }
    }
}

