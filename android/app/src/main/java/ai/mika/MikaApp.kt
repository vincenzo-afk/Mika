package ai.mika

import android.app.Application
import ai.mika.engine.BundledModelInstaller
import dagger.hilt.android.HiltAndroidApp

@HiltAndroidApp
class MikaApp : Application() {
    override fun onCreate() {
        super.onCreate()
        BundledModelInstaller.ensureInstalledAsync(this)
    }
}
