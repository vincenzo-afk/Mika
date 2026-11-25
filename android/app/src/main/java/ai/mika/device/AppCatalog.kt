package ai.mika.device

import android.content.Context
import android.content.Intent
import dagger.hilt.android.qualifiers.ApplicationContext
import javax.inject.Inject
import javax.inject.Singleton

data class AppEntry(
    val label: String,
    val packageName: String,
)

/**
 * Queries launchable apps via [PackageManager] (`docs/04` §2, `T5.6`).
 */
@Singleton
class AppCatalog @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    fun installedApps(): List<AppEntry> {
        val pm = context.packageManager
        val intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        return pm.queryIntentActivities(intent, 0)
            .map { info ->
                AppEntry(
                    label = info.loadLabel(pm).toString(),
                    packageName = info.activityInfo.packageName,
                )
            }
            .distinctBy { it.packageName }
    }

    fun resolve(name: String): AppEntry? {
        val q = name.trim().lowercase()
        if (q.isEmpty()) return null
        val apps = installedApps()
        return apps.firstOrNull { it.label.lowercase() == q }
            ?: apps.firstOrNull { it.label.lowercase().startsWith(q) }
            ?: apps.firstOrNull { it.label.lowercase().contains(q) }
    }
}

