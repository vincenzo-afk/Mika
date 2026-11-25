package ai.mika.a11y

import android.accessibilityservice.AccessibilityService
import android.view.accessibility.AccessibilityEvent
import java.util.concurrent.atomic.AtomicReference

/**
 * AccessibilityService providing UI tree observation and action execution (`docs/08`).
 */
class MikaAccessibilityService : AccessibilityService() {

    override fun onServiceConnected() {
        super.onServiceConnected()
        instance.set(this)
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        // Tree snapshots are pulled on-demand by Rust Observer::capture_ui().
    }

    override fun onInterrupt() {
        // No-op.
    }

    override fun onDestroy() {
        instance.compareAndSet(this, null)
        super.onDestroy()
    }

    companion object {
        private val instance = AtomicReference<MikaAccessibilityService?>(null)

        fun isConnected(): Boolean = instance.get() != null
        fun current(): MikaAccessibilityService? = instance.get()
    }
}

