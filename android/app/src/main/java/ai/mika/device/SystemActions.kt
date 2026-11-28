package ai.mika.device

import ai.mika.R
import android.app.NotificationManager
import android.app.SearchManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraManager
import android.media.AudioManager
import android.net.Uri
import android.os.BatteryManager
import android.provider.AlarmClock
import android.provider.MediaStore
import android.provider.Settings
import android.text.format.DateFormat
import android.view.KeyEvent
import org.json.JSONObject
import java.util.Date

/**
 * Executes `SystemCommand`s decided by the Rust engine through Android system APIs and
 * intents: alarms, timers, media keys, volume, maps, camera, torch and device facts. Kotlin
 * only executes; which command to run was decided in Rust.
 *
 * @param context a context allowed to start activities from the background (the
 *   AccessibilityService when connected).
 * @param say speaks a short answer (time, date, battery).
 */
class SystemActions(
    private val context: () -> Context,
    private val say: (String) -> Unit,
) {
    /** Runs the serialized command; returns whether Android accepted it. */
    fun run(commandJson: String): Boolean {
        val cmd = runCatching { JSONObject(commandJson) }.getOrNull() ?: return false
        return runCatching {
            when (cmd.optString("command")) {
                "set_alarm" -> setAlarm(cmd.getInt("hour"), cmd.getInt("minute"), cmd.optString("label"))
                "set_timer" -> setTimer(cmd.getInt("seconds"))
                "media" -> mediaKey(cmd.getString("op"))
                "volume" -> volume(cmd.getString("op"))
                "play_media" -> playMedia(cmd.getString("query"))
                "navigate" -> navigate(cmd.getString("place"))
                "camera" -> camera(cmd.getBoolean("selfie"))
                "tell" -> tell(cmd.getString("what"))
                "toggle" -> toggle(cmd.getString("setting"), cmd.getBoolean("on"))
                else -> false
            }
        }.getOrDefault(false)
    }

    private fun start(intent: Intent): Boolean = try {
        context().startActivity(intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        true
    } catch (_: ActivityNotFoundException) {
        false
    }

    private fun setAlarm(hour: Int, minute: Int, label: String): Boolean = start(
        Intent(AlarmClock.ACTION_SET_ALARM)
            .putExtra(AlarmClock.EXTRA_HOUR, hour)
            .putExtra(AlarmClock.EXTRA_MINUTES, minute)
            .putExtra(AlarmClock.EXTRA_SKIP_UI, true)
            .apply { if (label.isNotBlank()) putExtra(AlarmClock.EXTRA_MESSAGE, label) },
    )

    private fun setTimer(seconds: Int): Boolean = start(
        Intent(AlarmClock.ACTION_SET_TIMER)
            .putExtra(AlarmClock.EXTRA_LENGTH, seconds)
            .putExtra(AlarmClock.EXTRA_SKIP_UI, true),
    )

    private fun mediaKey(op: String): Boolean {
        val code = when (op) {
            "play" -> KeyEvent.KEYCODE_MEDIA_PLAY
            "pause" -> KeyEvent.KEYCODE_MEDIA_PAUSE
            "next" -> KeyEvent.KEYCODE_MEDIA_NEXT
            "previous" -> KeyEvent.KEYCODE_MEDIA_PREVIOUS
            else -> return false
        }
        val audio = context().getSystemService(AudioManager::class.java) ?: return false
        audio.dispatchMediaKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, code))
        audio.dispatchMediaKeyEvent(KeyEvent(KeyEvent.ACTION_UP, code))
        return true
    }

    private fun volume(op: String): Boolean {
        val audio = context().getSystemService(AudioManager::class.java) ?: return false
        val direction = when (op) {
            "up" -> AudioManager.ADJUST_RAISE
            "down" -> AudioManager.ADJUST_LOWER
            "mute" -> AudioManager.ADJUST_MUTE
            "unmute" -> AudioManager.ADJUST_UNMUTE
            else -> return false
        }
        audio.adjustStreamVolume(AudioManager.STREAM_MUSIC, direction, AudioManager.FLAG_SHOW_UI)
        return true
    }

    /** Hands "play X" to the user's media app; falls back to a YouTube search. */
    private fun playMedia(query: String): Boolean {
        val search = Intent(MediaStore.INTENT_ACTION_MEDIA_PLAY_FROM_SEARCH)
            .putExtra(MediaStore.EXTRA_MEDIA_FOCUS, "vnd.android.cursor.item/*")
            .putExtra(SearchManager.QUERY, query)
        if (search.resolveActivity(context().packageManager) != null && start(search)) return true
        return start(
            Intent(Intent.ACTION_VIEW, Uri.parse("https://www.youtube.com/results?search_query=${Uri.encode(query)}")),
        )
    }

    private fun navigate(place: String): Boolean {
        val turnByTurn = Intent(Intent.ACTION_VIEW, Uri.parse("google.navigation:q=${Uri.encode(place)}"))
        if (turnByTurn.resolveActivity(context().packageManager) != null) return start(turnByTurn)
        return start(Intent(Intent.ACTION_VIEW, Uri.parse("geo:0,0?q=${Uri.encode(place)}")))
    }

    private fun camera(selfie: Boolean): Boolean {
        val intent = Intent(MediaStore.INTENT_ACTION_STILL_IMAGE_CAMERA)
        if (selfie) {
            // Not standardized; these are the extras common camera apps honour.
            intent.putExtra("android.intent.extras.CAMERA_FACING", 1)
                .putExtra("android.intent.extras.LENS_FACING_FRONT", 1)
                .putExtra("android.intent.extra.USE_FRONT_CAMERA", true)
        }
        return start(intent)
    }

    private fun tell(what: String): Boolean {
        val ctx = context()
        val text = when (what) {
            "time" -> ctx.getString(R.string.tell_time, DateFormat.getTimeFormat(ctx).format(Date()))
            "date" -> ctx.getString(
                R.string.tell_date,
                DateFormat.format("EEEE, d MMMM yyyy", Date()).toString(),
            )
            "battery" -> {
                val bm = ctx.getSystemService(BatteryManager::class.java) ?: return false
                val pct = bm.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
                if (pct !in 0..100) return false
                val key = if (bm.isCharging) R.string.tell_battery_charging else R.string.tell_battery
                ctx.getString(key, pct)
            }
            else -> return false
        }
        say(text)
        return true
    }

    private fun toggle(setting: String, on: Boolean): Boolean = when (setting) {
        "flashlight" -> torch(on)
        // Since Android 10 apps cannot switch these directly; open the system panel instead.
        "wifi" -> start(Intent(Settings.Panel.ACTION_WIFI))
        "bluetooth" -> start(Intent(Settings.ACTION_BLUETOOTH_SETTINGS))
        "airplane" -> start(Intent(Settings.ACTION_AIRPLANE_MODE_SETTINGS))
        "dnd" -> dnd(on)
        else -> false
    }

    private fun torch(on: Boolean): Boolean {
        val cm = context().getSystemService(CameraManager::class.java) ?: return false
        val id = cm.cameraIdList.firstOrNull {
            cm.getCameraCharacteristics(it).get(CameraCharacteristics.FLASH_INFO_AVAILABLE) == true
        } ?: return false
        cm.setTorchMode(id, on)
        return true
    }

    private fun dnd(on: Boolean): Boolean {
        val nm = context().getSystemService(NotificationManager::class.java) ?: return false
        if (!nm.isNotificationPolicyAccessGranted) {
            return start(Intent(Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS))
        }
        nm.setInterruptionFilter(
            if (on) NotificationManager.INTERRUPTION_FILTER_PRIORITY else NotificationManager.INTERRUPTION_FILTER_ALL,
        )
        return true
    }
}
