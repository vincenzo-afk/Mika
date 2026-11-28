package ai.mika.engine

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow

sealed interface EngineEventUi {
    data class ConfirmationRequested(val confirmation: ConfirmationUi) : EngineEventUi
    data class Spoke(val text: String) : EngineEventUi
    data class Heard(val text: String) : EngineEventUi
    data class TaskFinished(val taskId: String, val outcome: OutcomeUi) : EngineEventUi
}

interface EngineRepository {
    val snapshot: StateFlow<EngineSnapshotUi>
    val events: Flow<EngineEventUi>

    fun startListening()
    fun submitText(text: String)
    fun cancel()
    fun respondConfirmation(requestId: Long, approved: Boolean)
    fun pause()
    fun resume()
}

