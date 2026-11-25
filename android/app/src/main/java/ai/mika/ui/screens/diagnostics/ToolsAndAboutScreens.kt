package ai.mika.ui.screens.diagnostics

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import ai.mika.BuildConfig
import ai.mika.device.DeviceMetricsSnapshot
import ai.mika.engine.EngineSnapshotUi
import ai.mika.ui.components.MetricTile
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

@Composable
fun DiagnosticsScreen(
    snapshot: EngineSnapshotUi,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Logs & Diagnostics", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = "Engine status: ${snapshot.status.name}", color = MikaTheme.colors.textPrimary)
                Text(text = "Mode: ${snapshot.mode.name}", color = MikaTheme.colors.textSecondary)
                Text(text = "Network: No INTERNET permission in offline build", color = MikaTheme.colors.textSecondary)
            }
        }
    }
}

@Composable
fun PerformanceScreen(
    metrics: DeviceMetricsSnapshot,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Performance Monitor", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MetricTile(
                label = "Memory (PSS)",
                value = metrics.pssMb?.toString(),
                unit = " MB",
            )
            MetricTile(
                label = "Battery",
                value = metrics.batteryPct?.toString(),
                unit = "%",
            )
            MetricTile(
                label = "Thermal status",
                value = metrics.thermalStatus?.toString(),
            )
        }
    }
}

@Composable
fun MacrosScreen(onBack: () -> Unit) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Macros", onBack = onBack)
        Column(modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding)) {
            MikaCard {
                Text(
                    text = "No user macros imported yet.",
                    color = MikaTheme.colors.textSecondary,
                )
            }
        }
    }
}

@Composable
fun AboutScreen(onBack: () -> Unit) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "About Mika", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = "Mika Assistant v${BuildConfig.VERSION_NAME}", color = MikaTheme.colors.textPrimary)
                Text(text = "FFI contract v${BuildConfig.FFI_VERSION}", color = MikaTheme.colors.textSecondary)
                Text(text = "100% offline on-device architecture", color = MikaTheme.colors.textSecondary)
            }
        }
    }
}

@Composable
fun TroubleshootingScreen(onBack: () -> Unit) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = "Troubleshooting", onBack = onBack)
        Column(
            modifier = Modifier.padding(horizontal = MikaSpacing.screenPadding),
            verticalArrangement = Arrangement.spacedBy(MikaSpacing.md),
        ) {
            MikaCard {
                Text(text = "Accessibility not connecting", color = MikaTheme.colors.textPrimary)
                Text(
                    text = "Check Android Settings -> Accessibility -> Mika, or verify if Advanced Protection Mode (AAPM) is enabled.",
                    color = MikaTheme.colors.textSecondary,
                )
            }
            MikaCard {
                Text(text = "Microphone blocked in background", color = MikaTheme.colors.textPrimary)
                Text(
                    text = "Android 14+ requires starting voice listening from the visible Mika app.",
                    color = MikaTheme.colors.textSecondary,
                )
            }
        }
    }
}

