package ai.mika.device

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.PowerManager
import androidx.core.content.ContextCompat
import ai.mika.a11y.MikaAccessibilityService
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import javax.inject.Inject
import javax.inject.Singleton

data class PermissionStatus(
    val micGranted: Boolean,
    val a11yConnected: Boolean,
    val notificationsGranted: Boolean,
    val batteryExempt: Boolean,
    val aapmEnabled: Boolean?,
)

/**
 * Real OS permission & capability checks; never fakes `Granted` (`docs/18`, `T3.2`).
 */
@Singleton
class PermissionStatusRepository @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    private val _status = MutableStateFlow(readCurrentStatus())
    val status: StateFlow<PermissionStatus> = _status.asStateFlow()

    fun refresh() {
        _status.value = readCurrentStatus()
    }

    private fun readCurrentStatus(): PermissionStatus {
        val mic = ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.RECORD_AUDIO,
        ) == PackageManager.PERMISSION_GRANTED

        val notif = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
        } else {
            val nm = context.getSystemService(NotificationManager::class.java)
            nm?.areNotificationsEnabled() ?: false
        }

        val pm = context.getSystemService(PowerManager::class.java)
        val batteryExempt = pm?.isIgnoringBatteryOptimizations(context.packageName) ?: false

        return PermissionStatus(
            micGranted = mic,
            a11yConnected = MikaAccessibilityService.isConnected(),
            notificationsGranted = notif,
            batteryExempt = batteryExempt,
            aapmEnabled = AdvancedProtection.isEnabled(context),
        )
    }
}

