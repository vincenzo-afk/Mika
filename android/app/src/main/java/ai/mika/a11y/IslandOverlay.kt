package ai.mika.a11y

import ai.mika.R
import ai.mika.engine.EngineSnapshotUi
import ai.mika.engine.EngineStateUi
import ai.mika.engine.StepStatusUi
import android.accessibilityservice.AccessibilityService
import android.animation.LayoutTransition
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.content.ContextCompat

/**
 * Dynamic-Island-style status pill drawn over every app as an accessibility overlay (no
 * "draw over other apps" permission needed). It renders engine state only: idle, listening,
 * thinking, the live step, the result, and Yes/No buttons for confirmations. Rust decides;
 * this view displays and forwards taps.
 */
class IslandOverlay(
    private val service: AccessibilityService,
    private val callbacks: Callbacks,
) {
    interface Callbacks {
        fun onTapIdle()
        fun onOpenApp()
        fun onConfirm(requestId: Long, approved: Boolean)
        fun onCancel()
    }

    private val wm = service.getSystemService(WindowManager::class.java)
    private val ctx = service
    private val dot = View(ctx)
    private val label = TextView(ctx)
    private val yes = pillButton(R.string.island_yes, R.color.island_yes)
    private val no = pillButton(R.string.island_no, R.color.island_no)
    private val stop = pillButton(R.string.island_stop, R.color.island_no)
    private val root = LinearLayout(ctx)
    private val params = WindowManager.LayoutParams(
        WindowManager.LayoutParams.WRAP_CONTENT,
        WindowManager.LayoutParams.WRAP_CONTENT,
        WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
        WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
            WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
        PixelFormat.TRANSLUCENT,
    ).apply {
        gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
        y = dp(6)
    }
    private var attached = false
    private var captionUntilMs = 0L
    private val clearCaption = Runnable { render(current) }
    private var current: EngineSnapshotUi? = null

    init {
        root.orientation = LinearLayout.HORIZONTAL
        root.gravity = Gravity.CENTER_VERTICAL
        root.layoutTransition = LayoutTransition()
        root.background = GradientDrawable().apply {
            cornerRadius = dp(24).toFloat()
            setColor(ContextCompat.getColor(ctx, R.color.island_background))
        }
        root.setPadding(dp(14), dp(8), dp(14), dp(8))
        root.minimumHeight = dp(36)

        dot.background = GradientDrawable().apply { shape = GradientDrawable.OVAL }
        root.addView(dot, LinearLayout.LayoutParams(dp(10), dp(10)).apply { marginEnd = dp(8) })

        label.setTextColor(ContextCompat.getColor(ctx, R.color.island_text))
        label.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
        label.maxLines = 2
        label.ellipsize = TextUtils.TruncateAt.END
        label.maxWidth = dp(240)
        root.addView(label)

        for (b in listOf(yes, no, stop)) {
            root.addView(b, LinearLayout.LayoutParams(dp(48), dp(36)).apply { marginStart = dp(6) })
        }

        root.setOnClickListener {
            val s = current
            if (s == null || s.state.isResting()) callbacks.onTapIdle() else callbacks.onOpenApp()
        }
        root.setOnLongClickListener {
            callbacks.onOpenApp()
            true
        }
        yes.setOnClickListener { current?.confirmation?.let { callbacks.onConfirm(it.requestId, true) } }
        no.setOnClickListener { current?.confirmation?.let { callbacks.onConfirm(it.requestId, false) } }
        stop.setOnClickListener { callbacks.onCancel() }
        render(null)
    }

    fun show() {
        if (attached) return
        runCatching { wm.addView(root, params) }.onSuccess { attached = true }
    }

    fun hide() {
        if (!attached) return
        runCatching { wm.removeView(root) }
        attached = false
    }

    /**
     * Shows [text] in place of the state label for [durationMs]: what the user said, or what
     * Mika replied. Must be called on the main thread.
     */
    fun showCaption(text: String, color: Int, durationMs: Long = CAPTION_MS) {
        captionUntilMs = System.currentTimeMillis() + durationMs
        label.text = text
        (dot.background as GradientDrawable).setColor(ContextCompat.getColor(ctx, color))
        root.removeCallbacks(clearCaption)
        root.postDelayed(clearCaption, durationMs)
    }

    /** Must be called on the main thread. */
    fun render(snapshot: EngineSnapshotUi?) {
        current = snapshot
        val captionShowing = System.currentTimeMillis() < captionUntilMs
        val state = snapshot?.state ?: EngineStateUi.Idle
        val task = snapshot?.task
        val confirmation = snapshot?.confirmation

        val (text, color) = when (state) {
            EngineStateUi.WakeDetected, EngineStateUi.Listening ->
                ctx.getString(R.string.island_listening) to R.color.island_listening
            EngineStateUi.Transcribing, EngineStateUi.Understanding, EngineStateUi.Planning ->
                ctx.getString(R.string.island_thinking) to R.color.island_working
            EngineStateUi.Observing, EngineStateUi.Executing, EngineStateUi.Verifying -> {
                val step = task?.steps?.lastOrNull { it.status == StepStatusUi.InProgress }
                    ?: task?.steps?.lastOrNull()
                (step?.title ?: ctx.getString(R.string.island_working)) to R.color.island_working
            }
            EngineStateUi.AwaitingConfirmation ->
                ctx.getString(R.string.island_confirm, confirmation?.actionText.orEmpty()) to
                    R.color.island_confirm
            EngineStateUi.Completed ->
                (task?.result?.summary ?: ctx.getString(R.string.island_idle)) to R.color.island_yes
            EngineStateUi.Failed ->
                (task?.result?.summary ?: ctx.getString(R.string.island_idle)) to R.color.island_no
            EngineStateUi.Idle, EngineStateUi.Cancelled ->
                ctx.getString(R.string.island_idle) to R.color.island_idle
        }
        // A live caption wins over routine state text, but never hides a confirmation.
        if (!captionShowing || state == EngineStateUi.AwaitingConfirmation) {
            label.text = text
            (dot.background as GradientDrawable).setColor(ContextCompat.getColor(ctx, color))
        }
        val level = snapshot?.inputLevel?.takeIf { state == EngineStateUi.Listening } ?: 0f
        dot.scaleX = 1f + level
        dot.scaleY = 1f + level

        val confirming = state == EngineStateUi.AwaitingConfirmation && confirmation != null
        yes.visibility = if (confirming) View.VISIBLE else View.GONE
        no.visibility = if (confirming) View.VISIBLE else View.GONE
        stop.visibility = if (state.isWorking()) View.VISIBLE else View.GONE
        root.contentDescription = text
    }

    private fun pillButton(textRes: Int, colorRes: Int) = TextView(ctx).apply {
        setText(textRes)
        gravity = Gravity.CENTER
        setTextColor(ContextCompat.getColor(ctx, R.color.island_text))
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
        background = GradientDrawable().apply {
            cornerRadius = dp(18).toFloat()
            setColor(ContextCompat.getColor(ctx, colorRes))
        }
        visibility = View.GONE
    }

    private fun dp(v: Int): Int = (v * ctx.resources.displayMetrics.density).toInt()

    private fun EngineStateUi.isResting() = this == EngineStateUi.Idle ||
        this == EngineStateUi.Completed || this == EngineStateUi.Failed ||
        this == EngineStateUi.Cancelled

    private fun EngineStateUi.isWorking() = this == EngineStateUi.Observing ||
        this == EngineStateUi.Executing || this == EngineStateUi.Verifying ||
        this == EngineStateUi.Planning || this == EngineStateUi.Understanding

    private companion object {
        const val CAPTION_MS = 3000L
    }
}
