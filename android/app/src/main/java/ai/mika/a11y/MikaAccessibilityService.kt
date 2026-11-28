package ai.mika.a11y

import ai.mika.MikaActivity
import ai.mika.R
import ai.mika.engine.EngineEventUi
import ai.mika.engine.EngineRepository
import ai.mika.service.MikaForegroundService
import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.graphics.Rect
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import dagger.hilt.android.AndroidEntryPoint
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import java.util.concurrent.atomic.AtomicReference
import javax.inject.Inject

/**
 * AccessibilityService providing UI tree observation and action execution (`docs/08`).
 */
@AndroidEntryPoint
class MikaAccessibilityService : AccessibilityService() {

    @Inject
    lateinit var engineRepository: EngineRepository

    private val mainScope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var island: IslandOverlay? = null

    override fun onServiceConnected() {
        super.onServiceConnected()
        instance.set(this)
        // Android keeps an enabled accessibility service alive, so it anchors Mika in the
        // background: it shows the island and makes sure the engine's service is running.
        runCatching { startForegroundService(Intent(this, MikaForegroundService::class.java)) }
        island = IslandOverlay(
            this,
            object : IslandOverlay.Callbacks {
                override fun onTapIdle() = engineRepository.startListening()
                override fun onOpenApp() {
                    startActivity(
                        Intent(this@MikaAccessibilityService, MikaActivity::class.java)
                            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP),
                    )
                }
                override fun onConfirm(requestId: Long, approved: Boolean) =
                    engineRepository.respondConfirmation(requestId, approved)
                override fun onCancel() = engineRepository.cancel()
            },
        ).also { it.show() }
        mainScope.launch {
            engineRepository.snapshot.collect { island?.render(it) }
        }
        mainScope.launch {
            engineRepository.events.collect { ev ->
                when (ev) {
                    is EngineEventUi.Heard ->
                        island?.showCaption("“${ev.text}”", R.color.island_listening)
                    is EngineEventUi.Spoke -> island?.showCaption(ev.text, R.color.island_working)
                    else -> Unit
                }
            }
        }
    }

    /**
     * Root of the app the user is looking at. `rootInActiveWindow` is null or points at an
     * overlay (picture-in-picture, system UI) during transitions, so fall back to the focused,
     * then the largest, application window.
     */
    fun appRoot(): AccessibilityNodeInfo? {
        rootInActiveWindow?.let { if (it.packageName != null && it.packageName != SYSTEM_UI) return it }
        val apps = windows.filter {
            it.type == AccessibilityWindowInfo.TYPE_APPLICATION && !it.isInPictureInPictureMode
        }
        val chosen = apps.firstOrNull { it.isFocused }
            ?: apps.firstOrNull { it.isActive }
            ?: apps.maxByOrNull { w -> Rect().also(w::getBoundsInScreen).let { it.width() * it.height() } }
        return chosen?.root ?: rootInActiveWindow
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        // Tree snapshots are pulled on-demand by Rust Observer::capture_ui().
    }

    override fun onInterrupt() {
        // No-op.
    }

    override fun onDestroy() {
        mainScope.cancel()
        island?.hide()
        island = null
        instance.compareAndSet(this, null)
        super.onDestroy()
    }

    companion object {
        private const val SYSTEM_UI = "com.android.systemui"
        private val instance = AtomicReference<MikaAccessibilityService?>(null)

        fun isConnected(): Boolean = instance.get() != null
        fun current(): MikaAccessibilityService? = instance.get()
    }
}

