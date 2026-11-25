package ai.mika.device

import android.content.Context
import android.os.Build
import java.util.concurrent.Executor

/**
 * Queries Android Advanced Protection Mode (AAPM) where supported (Android 16+ / API 36+).
 * Returns `null` when unavailable or unknown — never guesses `false` (`docs/11`).
 */
object AdvancedProtection {
    fun isEnabled(context: Context): Boolean? {
        if (Build.VERSION.SDK_INT < 36) {
            return null
        }
        return runCatching {
            val cls = Class.forName("android.security.advancedprotection.AdvancedProtectionManager")
            val manager = context.getSystemService(cls) ?: return null
            val method = cls.getMethod("isAdvancedProtectionEnabled")
            method.invoke(manager) as? Boolean
        }.getOrNull()
    }

    fun registerCallback(
        context: Context,
        executor: Executor,
        onChanged: (Boolean) -> Unit,
    ): Boolean {
        if (Build.VERSION.SDK_INT < 36) {
            return false
        }
        return runCatching {
            val cls = Class.forName("android.security.advancedprotection.AdvancedProtectionManager")
            val callbackCls = Class.forName(
                "android.security.advancedprotection.AdvancedProtectionManager\$Callback",
            )
            val manager = context.getSystemService(cls) ?: return false
            val proxy = java.lang.reflect.Proxy.newProxyInstance(
                callbackCls.classLoader,
                arrayOf(callbackCls),
            ) { _, method, args ->
                if (method.name == "onAdvancedProtectionChanged" && args != null && args.isNotEmpty()) {
                    (args[0] as? Boolean)?.let(onChanged)
                }
                null
            }
            val register = cls.getMethod("registerCallback", Executor::class.java, callbackCls)
            register.invoke(manager, executor, proxy)
            true
        }.getOrDefault(false)
    }
}

