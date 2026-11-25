package ai.mika

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import ai.mika.engine.EngineRepository
import ai.mika.ui.nav.MikaNavHost
import ai.mika.ui.theme.MikaTheme
import dagger.hilt.android.AndroidEntryPoint
import javax.inject.Inject

@AndroidEntryPoint
class MikaActivity : ComponentActivity() {
    @Inject
    lateinit var engineRepository: EngineRepository

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            MikaTheme {
                MikaNavHost(engine = engineRepository)
            }
        }
    }
}
