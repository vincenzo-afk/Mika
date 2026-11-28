package ai.mika.debug

import ai.mika.engine.EngineRepository
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.speech.tts.TextToSpeech
import dagger.hilt.android.AndroidEntryPoint
import javax.inject.Inject

/**
 * Debug-only entry point for driving the real engine from adb without speaking:
 * `adb shell am broadcast -a ai.mika.debug.COMMAND -p ai.mika.assistant --es text "open settings"`.
 * Only the shell user can deliver it (the receiver requires the DUMP permission).
 */
@AndroidEntryPoint
class DebugCommandReceiver : BroadcastReceiver() {

    @Inject
    lateinit var engineRepository: EngineRepository

    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            ACTION_COMMAND -> intent.getStringExtra(EXTRA_TEXT)?.let(engineRepository::submitText)
            ACTION_CANCEL -> engineRepository.cancel()
            ACTION_SAY -> intent.getStringExtra(EXTRA_TEXT)?.let { sayAloud(context, it) }
            ACTION_PROBE -> probeWindows(context)
        }
    }

    /** Writes what the AccessibilityService sees to files/probe.txt (logcat is unreliable here). */
    private fun probeWindows(context: Context) {
        val svc = ai.mika.a11y.MikaAccessibilityService.current()
        val text = buildString {
            appendLine("service=${svc != null}")
            if (svc != null) {
                val active = runCatching { svc.rootInActiveWindow }.getOrNull()
                appendLine("active=${active?.packageName} children=${active?.childCount}")
                appendLine("appRoot=${runCatching { svc.appRoot()?.packageName }.getOrElse { "ERR $it" }}")
                fun dump(n: android.view.accessibility.AccessibilityNodeInfo?, depth: Int) {
                    if (n == null || depth > 30) return
                    val r = android.graphics.Rect().also(n::getBoundsInScreen)
                    if (n.text != null || n.contentDescription != null || n.viewIdResourceName != null) {
                        appendLine("  node text=${n.text} desc=${n.contentDescription} id=${n.viewIdResourceName} click=${n.isClickable} $r")
                    }
                    for (i in 0 until n.childCount) dump(n.getChild(i), depth + 1)
                }
                dump(svc.appRoot(), 0)
                runCatching { svc.windows }.getOrNull()?.forEach { w ->
                    appendLine("win type=${w.type} focused=${w.isFocused} active=${w.isActive} pkg=${w.root?.packageName} title=${w.title}")
                }
            }
        }
        java.io.File(context.filesDir, "probe.txt").writeText(text)
    }

    /**
     * Plays [text] through the phone speaker so Mika's own microphone hears it like a person
     * speaking: an end-to-end test of wake phrase + Whistle without anyone in the room.
     */
    private fun sayAloud(context: Context, text: String) {
        val pending = goAsync()
        var tts: TextToSpeech? = null
        tts = TextToSpeech(context.applicationContext) { status ->
            val engine = tts
            if (status == TextToSpeech.SUCCESS && engine != null) {
                engine.speak(text, TextToSpeech.QUEUE_FLUSH, null, "mika-debug-say")
            }
            pending.finish()
        }
    }

    companion object {
        const val ACTION_COMMAND = "ai.mika.debug.COMMAND"
        const val ACTION_CANCEL = "ai.mika.debug.CANCEL"
        const val ACTION_SAY = "ai.mika.debug.SAY"
        const val ACTION_PROBE = "ai.mika.debug.PROBE"
        const val EXTRA_TEXT = "text"
    }
}
