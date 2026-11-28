package ai.mika

import android.Manifest
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import ai.mika.a11y.MikaAccessibilityService
import ai.mika.device.PermissionStatusRepository
import ai.mika.engine.EngineRepository
import ai.mika.service.MikaForegroundService
import ai.mika.ui.nav.MikaNavHost
import ai.mika.ui.theme.MikaTheme
import dagger.hilt.android.AndroidEntryPoint
import javax.inject.Inject

@AndroidEntryPoint
class MikaActivity : ComponentActivity() {
    @Inject
    lateinit var engineRepository: EngineRepository

    @Inject
    lateinit var permissionStatusRepository: PermissionStatusRepository

    private val permissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { _ ->
        permissionStatusRepository.refresh()
        startMikaService()
        if (!MikaAccessibilityService.isConnected()) {
            openAccessibilitySettings()
        } else {
            requestBatteryExemption()
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            MikaTheme {
                MikaNavHost(engine = engineRepository)
            }
        }

        // Request runtime permissions (mic + notifications) first;
        // accessibility & battery exemption follow in the callback.
        val permsToRequest = buildList {
            add(Manifest.permission.RECORD_AUDIO)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                add(Manifest.permission.POST_NOTIFICATIONS)
            }
        }
        permissionLauncher.launch(permsToRequest.toTypedArray())
    }

    override fun onResume() {
        super.onResume()
        permissionStatusRepository.refresh()
        engineRepository.resume()
        startMikaService()
    }

    private fun startMikaService() {
        val intent = Intent(this, MikaForegroundService::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(intent)
        } else {
            startService(intent)
        }
    }

    private fun openAccessibilitySettings() {
        val intent = Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        startActivity(intent)
    }

    @Suppress("DEPRECATION")
    private fun requestBatteryExemption() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            val pm = getSystemService(android.os.PowerManager::class.java)
            if (pm != null && !pm.isIgnoringBatteryOptimizations(packageName)) {
                val intent = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)
                intent.data = Uri.parse("package:$packageName")
                startActivity(intent)
            }
        }
    }
}
