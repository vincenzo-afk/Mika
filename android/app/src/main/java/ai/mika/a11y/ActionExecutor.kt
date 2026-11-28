package ai.mika.a11y

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.content.Intent
import android.graphics.Path
import android.net.Uri
import android.os.Bundle
import android.view.accessibility.AccessibilityNodeInfo
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * Executes lowered actions through [MikaAccessibilityService] (`docs/07`, `docs/08`).
 */
class ActionExecutor(
    private val serviceProvider: () -> MikaAccessibilityService? = { MikaAccessibilityService.current() },
) {
    sealed interface Result {
        data object Ok : Result
        data object NotFound : Result
        data class Failed(val reason: String) : Result
    }

    fun performGlobalBack(): Result = performGlobal(AccessibilityService.GLOBAL_ACTION_BACK)
    fun performGlobalHome(): Result = performGlobal(AccessibilityService.GLOBAL_ACTION_HOME)
    fun performGlobalRecents(): Result = performGlobal(AccessibilityService.GLOBAL_ACTION_RECENTS)
    fun performOpenNotifications(): Result =
        performGlobal(AccessibilityService.GLOBAL_ACTION_NOTIFICATIONS)
    fun performOpenQuickSettings(): Result =
        performGlobal(AccessibilityService.GLOBAL_ACTION_QUICK_SETTINGS)

    fun openApp(packageName: String): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        val launch = svc.packageManager.getLaunchIntentForPackage(packageName)
            ?: return Result.NotFound
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        svc.startActivity(launch)
        return Result.Ok
    }

    fun tapXy(x: Float, y: Float): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        val path = Path().apply { moveTo(x, y) }
        val stroke = GestureDescription.StrokeDescription(path, 0L, 60L)
        val gesture = GestureDescription.Builder().addStroke(stroke).build()
        val dispatched = svc.dispatchGesture(gesture, null, null)
        return if (dispatched) Result.Ok else Result.Failed("dispatchGesture failed")
    }

    fun longPressXy(x: Float, y: Float): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        val path = Path().apply { moveTo(x, y) }
        val stroke = GestureDescription.StrokeDescription(path, 0L, 650L)
        val gesture = GestureDescription.Builder().addStroke(stroke).build()
        val dispatched = svc.dispatchGesture(gesture, null, null)
        return if (dispatched) Result.Ok else Result.Failed("longPress dispatchGesture failed")
    }

    fun swipe(x1: Float, y1: Float, x2: Float, y2: Float, durationMs: Long): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        val path = Path().apply {
            moveTo(x1, y1)
            lineTo(x2, y2)
        }
        val stroke = GestureDescription.StrokeDescription(path, 0L, durationMs.coerceIn(50L, 3000L))
        val gesture = GestureDescription.Builder().addStroke(stroke).build()
        val dispatched = svc.dispatchGesture(gesture, null, null)
        return if (dispatched) Result.Ok else Result.Failed("dispatchGesture failed")
    }

    /** Opens [url] in the user's default browser; the browser, not Mika, goes online. */
    fun openUrl(url: String): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (intent.resolveActivity(svc.packageManager) == null) return Result.NotFound
        svc.startActivity(intent)
        return Result.Ok
    }

    /**
     * Holds at (x1, y1) long enough to pick the item up, then moves to (x2, y2) without lifting.
     * Must run off the main thread: it waits for the first half of the gesture to finish.
     */
    fun drag(x1: Float, y1: Float, x2: Float, y2: Float): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        val hold = GestureDescription.StrokeDescription(
            Path().apply { moveTo(x1, y1) },
            0L,
            DRAG_HOLD_MS,
            true,
        )
        if (!dispatchAndWait(svc, hold)) return Result.Failed("drag hold failed")
        val move = hold.continueStroke(
            Path().apply {
                moveTo(x1, y1)
                lineTo(x2, y2)
            },
            0L,
            DRAG_MOVE_MS,
            false,
        )
        return if (dispatchAndWait(svc, move)) Result.Ok else Result.Failed("drag move failed")
    }

    private fun dispatchAndWait(
        svc: MikaAccessibilityService,
        stroke: GestureDescription.StrokeDescription,
    ): Boolean {
        val latch = CountDownLatch(1)
        var completed = false
        val callback = object : AccessibilityService.GestureResultCallback() {
            override fun onCompleted(gestureDescription: GestureDescription?) {
                completed = true
                latch.countDown()
            }

            override fun onCancelled(gestureDescription: GestureDescription?) {
                latch.countDown()
            }
        }
        val gesture = GestureDescription.Builder().addStroke(stroke).build()
        if (!svc.dispatchGesture(gesture, callback, null)) return false
        return latch.await(GESTURE_TIMEOUT_MS, TimeUnit.MILLISECONDS) && completed
    }

    fun setText(node: AccessibilityNodeInfo?, text: String, submit: Boolean = false): Result {
        val svc = serviceProvider()
        val target = node
            ?: svc?.findFocus(AccessibilityNodeInfo.FOCUS_INPUT)
            ?: findFirstEditable(svc?.appRoot())
            ?: return Result.NotFound
        val args = Bundle().apply {
            putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, text)
        }
        val ok = target.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)
        if (ok && submit) {
            target.performAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_IME_ENTER.id)
        }
        return if (ok) Result.Ok else Result.Failed("ACTION_SET_TEXT failed")
    }

    private fun findFirstEditable(root: AccessibilityNodeInfo?): AccessibilityNodeInfo? {
        if (root == null) return null
        if (root.isEditable && root.isVisibleToUser) return root
        for (i in 0 until root.childCount) {
            val found = findFirstEditable(root.getChild(i))
            if (found != null) return found
        }
        return null
    }

    private fun performGlobal(action: Int): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        return if (svc.performGlobalAction(action)) {
            Result.Ok
        } else {
            Result.Failed("performGlobalAction($action) failed")
        }
    }

    private companion object {
        const val DRAG_HOLD_MS = 600L
        const val DRAG_MOVE_MS = 500L
        const val GESTURE_TIMEOUT_MS = 3000L
    }
}
