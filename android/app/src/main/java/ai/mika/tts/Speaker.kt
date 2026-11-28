package ai.mika.tts

import android.content.Context
import android.speech.tts.TextToSpeech
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Offline-capable Android [TextToSpeech] wrapper (`docs/08`, `T5.5`).
 */
class Speaker(context: Context) : TextToSpeech.OnInitListener {
    private val ready = AtomicBoolean(false)
    private val tts: TextToSpeech = TextToSpeech(context.applicationContext, this)

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            tts.language = Locale.getDefault()
            ready.set(true)
        }
    }

    fun isReady(): Boolean = ready.get()

    /** True while Mika's own voice is playing, so the microphone can ignore it. */
    fun isSpeaking(): Boolean = ready.get() && tts.isSpeaking

    fun say(text: String) {
        if (!ready.get() || text.isBlank()) return
        tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "mika-${System.nanoTime()}")
    }

    fun stop() {
        if (ready.get()) {
            tts.stop()
        }
    }

    fun shutdown() {
        ready.set(false)
        tts.shutdown()
    }
}

