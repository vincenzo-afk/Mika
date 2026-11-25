package ai.mika.device

import android.content.Context
import android.os.BatteryManager
import android.os.Debug
import android.os.PowerManager

data class DeviceMetricsSnapshot(
    val pssMb: Int?,
    val batteryPct: Int?,
    val thermalStatus: Int?,
)

/**
 * Real Android device telemetry collectors (`docs/26-diagnostics-and-metrics.md`).
 * Returns `null` when unavailable — never fabricates `0`.
 */
object AndroidDeviceCollectors {
    fun sample(context: Context): DeviceMetricsSnapshot {
        val memInfo = Debug.MemoryInfo()
        Debug.getMemoryInfo(memInfo)
        val pssKb = memInfo.totalPss
        val pssMb = if (pssKb > 0) pssKb / 1024 else null

        val bm = context.getSystemService(BatteryManager::class.java)
        val rawBat = bm?.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
        val batteryPct = if (rawBat != null && rawBat in 0..100) rawBat else null

        val pm = context.getSystemService(PowerManager::class.java)
        val thermalStatus = pm?.currentThermalStatus

        return DeviceMetricsSnapshot(
            pssMb = pssMb,
            batteryPct = batteryPct,
            thermalStatus = thermalStatus,
        )
    }
}

