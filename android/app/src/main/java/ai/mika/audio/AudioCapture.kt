package ai.mika.audio

import android.annotation.SuppressLint
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

/**
 * 16 kHz mono PCM16 audio capture delivering 20 ms (320-sample) frames (`docs/08`, `docs/09`).
 */
class AudioCapture(
    private val onFrame: (ShortArray) -> Unit,
) {
    private val running = AtomicBoolean(false)
    private var worker: Thread? = null

    @SuppressLint("MissingPermission")
    fun start(): Boolean {
        if (running.get()) return true
        val minBuf = AudioRecord.getMinBufferSize(
            SAMPLE_RATE,
            AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
        )
        if (minBuf <= 0) return false

        val record = AudioRecord(
            MediaRecorder.AudioSource.VOICE_RECOGNITION,
            SAMPLE_RATE,
            AudioFormat.CHANNEL_IN_MONO,
            AudioFormat.ENCODING_PCM_16BIT,
            maxOf(minBuf, FRAME_SAMPLES * 4),
        )
        if (record.state != AudioRecord.STATE_INITIALIZED) {
            record.release()
            return false
        }

        running.set(true)
        record.startRecording()
        worker = thread(name = "mika-audio", isDaemon = true) {
            val frame = ShortArray(FRAME_SAMPLES)
            try {
                while (running.get()) {
                    val read = record.read(frame, 0, frame.size)
                    if (read == frame.size) {
                        onFrame(frame.copyOf())
                    } else {
                        android.util.Log.w("MikaAudio", "AudioRecord.read returned $read")
                        if (read < 0) Thread.sleep(50)
                    }
                }
            } finally {
                runCatching { record.stop() }
                record.release()
            }
        }
        return true
    }

    fun stop() {
        running.set(false)
        worker?.join(300)
        worker = null
    }

    companion object {
        const val SAMPLE_RATE = 16_000
        const val FRAME_SAMPLES = 320 // 20 ms at 16 kHz
    }
}

