package ai.mika.a11y

import android.accessibilityservice.AccessibilityService
import android.accessibilityservice.GestureDescription
import android.content.Intent
import android.graphics.Path
import android.os.Bundle
import android.view.accessibility.AccessibilityNodeInfo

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

    fun setText(node: AccessibilityNodeInfo?, text: String): Result {
        if (node == null) return Result.NotFound
        val args = Bundle().apply {
            putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, text)
        }
        val ok = node.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, args)
        return if (ok) Result.Ok else Result.Failed("ACTION_SET_TEXT failed")
    }

    private fun performGlobal(action: Int): Result {
        val svc = serviceProvider() ?: return Result.Failed("AccessibilityService not connected")
        return if (svc.performGlobalAction(action)) {
            Result.Ok
        } else {
            Result.Failed("performGlobalAction($action) failed")
        }
    }
}

