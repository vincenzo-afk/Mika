package ai.mika.vision

import android.accessibilityservice.AccessibilityService
import android.graphics.Bitmap
import android.view.Display
import ai.mika.a11y.MikaAccessibilityService
import java.io.ByteArrayOutputStream
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * Captures screenshots via [AccessibilityService.takeScreenshot] (API 30+, `docs/08`, `T5.3`).
 */
object ScreenshotProvider {
    sealed interface Result {
        data class Ok(val width: Int, val height: Int, val pngBytes: ByteArray) : Result
        data object SecureWindow : Result
        data class Unavailable(val reason: String) : Result
    }

    fun capture(service: MikaAccessibilityService? = MikaAccessibilityService.current()): Result {
        val svc = service ?: return Result.Unavailable("AccessibilityService not connected")
        val latch = CountDownLatch(1)
        var outcome: Result = Result.Unavailable("Timeout")

        svc.takeScreenshot(
            Display.DEFAULT_DISPLAY,
            svc.mainExecutor,
            object : AccessibilityService.TakeScreenshotCallback {
                override fun onSuccess(screenshot: AccessibilityService.ScreenshotResult) {
                    val hw = screenshot.hardwareBuffer
                    val bmp = Bitmap.wrapHardwareBuffer(hw, screenshot.colorSpace)
                    hw.close()
                    if (bmp == null) {
                        outcome = Result.Unavailable("Null bitmap")
                    } else {
                        val sw = bmp.copy(Bitmap.Config.ARGB_8888, false)
                        val baos = ByteArrayOutputStream()
                        sw.compress(Bitmap.CompressFormat.PNG, 90, baos)
                        outcome = Result.Ok(sw.width, sw.height, baos.toByteArray())
                        sw.recycle()
                        bmp.recycle()
                    }
                    latch.countDown()
                }

                override fun onFailure(errorCode: Int) {
                    outcome = if (errorCode == AccessibilityService.ERROR_TAKE_SCREENSHOT_SECURE_WINDOW) {
                        Result.SecureWindow
                    } else {
                        Result.Unavailable("Screenshot error $errorCode")
                    }
                    latch.countDown()
                }
            },
        )

        latch.await(2, TimeUnit.SECONDS)
        return outcome
    }
}

