package ai.mika

import ai.mika.engine.EngineStateUi
import ai.mika.engine.FakeEngineRepository
import ai.mika.engine.FakeScenario
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test

class FakeEngineRepositoryTest {

    @Test
    fun startListening_and_cancel_update_snapshot_state() = runTest {
        val repo = FakeEngineRepository()
        assertEquals(EngineStateUi.Idle, repo.snapshot.value.state)

        repo.startListening()
        assertEquals(EngineStateUi.Listening, repo.snapshot.value.state)

        repo.cancel()
        assertEquals(EngineStateUi.Cancelled, repo.snapshot.value.state)
    }

    @Test
    fun mode_scenarios_update_mode_and_models() = runTest {
        val repo = FakeEngineRepository()
        repo.runScenario(FakeScenario.ModelsMissing)
        // Give coroutine a moment to dispatch on Default dispatcher
        Thread.sleep(50)
        assertEquals(0, repo.snapshot.value.modelsLoaded)
    }
}

