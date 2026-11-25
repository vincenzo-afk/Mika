package ai.mika.ui.screens.settings

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import ai.mika.R
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.nav.Routes
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun SettingsScreen(onNavigate: (String) -> Unit) {
    val entries = listOf(
        "Security Center" to Routes.SECURITY,
        "Voice & Audio" to Routes.SETTINGS_VOICE,
        "AI & Models" to Routes.SETTINGS_AI,
        "Automation & Limits" to Routes.SETTINGS_AUTOMATION,
        "Privacy & Traces" to Routes.SETTINGS_PRIVACY,
        "Macros" to Routes.SETTINGS_MACROS,
        "Logs & Diagnostics" to Routes.SETTINGS_DIAGNOSTICS,
        "Performance Monitor" to Routes.SETTINGS_PERFORMANCE,
        "Troubleshooting" to Routes.SETTINGS_TROUBLESHOOTING,
        "About Mika" to Routes.SETTINGS_ABOUT,
    )

    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = stringResource(R.string.nav_settings))
        LazyColumn(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.sm),
        ) {
            items(entries) { (label, route) ->
                MikaCard(
                    modifier = Modifier
                        .defaultMinSize(minHeight = MikaSpacing.touchTargetMin)
                        .clickable { onNavigate(route) },
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(text = label, color = MikaTheme.colors.textPrimary)
                        Text(text = ">", color = MikaTheme.colors.textSecondary)
                    }
                }
            }
        }
    }
}

