package ai.mika.engine

import android.content.Context
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import java.io.File

/**
 * Copies any pre-bundled models from `assets/models/` into `filesDir/models/incoming/`
 * on first launch so offline APKs can ship with default models (`docs/15-build-release.md`).
 */
object BundledModelInstaller {
    private val ioScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    fun ensureInstalledAsync(context: Context) {
        val appContext = context.applicationContext
        ioScope.launch {
            installSync(appContext)
        }
    }

    internal fun installSync(context: Context): Int {
        val assetManager = context.assets
        val entries = runCatching { assetManager.list("models") }.getOrNull() ?: return 0
        if (entries.isEmpty()) return 0

        val destDir = File(context.filesDir, "models/incoming").apply { mkdirs() }
        var copied = 0
        for (name in entries) {
            if (name.isBlank()) continue
            val target = File(destDir, name)
            if (target.exists() && target.length() > 0L) continue

            val tmp = File(destDir, "$name.tmp")
            runCatching {
                assetManager.open("models/$name").use { input ->
                    tmp.outputStream().use { output ->
                        input.copyTo(output)
                    }
                }
                if (tmp.renameTo(target)) {
                    copied++
                } else {
                    tmp.delete()
                }
            }.onFailure {
                tmp.delete()
            }
        }
        return copied
    }
}

