package ai.mika.engine

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

enum class FakeScenario {
    QuickOpenSettings,
    MultiStepWithConfirmation,
    FailureNotFound,
    A11yLost,
    ModelsMissing,
    ModeDeterministic,
    EngineError,
}

/**
 * Debug-only [EngineRepository] emitting deterministic state sequences for UI development & tests.
 */
class FakeEngineRepository(
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Default),
) : EngineRepository {

    private var seqCounter = 1L

    private val _snapshot = MutableStateFlow(
        EngineSnapshotUi(
            status = EngineStatusUi.Ready,
            mode = ModeUi.Full,
            state = EngineStateUi.Idle,
            task = null,
            micActive = false,
            inputLevel = null,
            modelsLoaded = 2,
            modelsRequired = 2,
            confirmation = null,
            seq = seqCounter,
        ),
    )
    override val snapshot: StateFlow<EngineSnapshotUi> = _snapshot.asStateFlow()

    private val _events = MutableSharedFlow<EngineEventUi>(extraBufferCapacity = 16)
    override val events: Flow<EngineEventUi> = _events.asSharedFlow()

    fun runScenario(scenario: FakeScenario) {
        scope.launch {
            when (scenario) {
                FakeScenario.QuickOpenSettings -> {
                    emitState(EngineStateUi.Understanding, "Open Settings")
                    delay(120)
                    emitState(EngineStateUi.Executing, "Open Settings")
                    delay(180)
                    emitCompleted("Open Settings", "Opened Settings")
                }
                FakeScenario.MultiStepWithConfirmation -> {
                    emitState(EngineStateUi.Observing, "Send message to Sam")
                    delay(150)
                    emitState(EngineStateUi.Planning, "Send message to Sam")
                    delay(150)
                    val conf = ConfirmationUi(
                        requestId = 42L,
                        category = ConfirmCategoryUi.Send,
                        actionText = "Tap \"Send\"",
                        targetApp = "com.example.chat",
                        content = "On my way",
                        reason = "Requires confirmation (Send)",
                        expiresMs = System.currentTimeMillis() + 30_000L,
                    )
                    _snapshot.value = _snapshot.value.copy(
                        state = EngineStateUi.AwaitingConfirmation,
                        confirmation = conf,
                        seq = ++seqCounter,
                    )
                    _events.tryEmit(EngineEventUi.ConfirmationRequested(conf))
                }
                FakeScenario.FailureNotFound -> {
                    emitState(EngineStateUi.Observing, "Tap Missing Button")
                    delay(150)
                    _snapshot.value = _snapshot.value.copy(
                        state = EngineStateUi.Failed,
                        task = TaskUi(
                            taskId = "fake-fail",
                            command = "Tap Missing Button",
                            targetApp = "com.example.app",
                            startedMs = 0L,
                            finishedMs = 300L,
                            steps = emptyList(),
                            plannedTotal = null,
                            result = TaskResultUi(OutcomeUi.Failed, "Element not found", 2005),
                        ),
                        seq = ++seqCounter,
                    )
                }
                FakeScenario.A11yLost -> {
                    _snapshot.value = _snapshot.value.copy(
                        mode = ModeUi.VoiceOnly,
                        state = EngineStateUi.Idle,
                        seq = ++seqCounter,
                    )
                }
                FakeScenario.ModelsMissing -> {
                    _snapshot.value = _snapshot.value.copy(
                        mode = ModeUi.Deterministic,
                        modelsLoaded = 0,
                        modelsRequired = 2,
                        seq = ++seqCounter,
                    )
                }
                FakeScenario.ModeDeterministic -> {
                    _snapshot.value = _snapshot.value.copy(
                        mode = ModeUi.Deterministic,
                        seq = ++seqCounter,
                    )
                }
                FakeScenario.EngineError -> {
                    _snapshot.value = _snapshot.value.copy(
                        status = EngineStatusUi.Error,
                        state = EngineStateUi.Idle,
                        seq = ++seqCounter,
                    )
                }
            }
        }
    }

    override fun startListening() {
        _snapshot.value = _snapshot.value.copy(
            state = EngineStateUi.Listening,
            micActive = true,
            seq = ++seqCounter,
        )
    }

    override fun submitText(text: String) {
        runScenario(FakeScenario.QuickOpenSettings)
    }

    override fun cancel() {
        _snapshot.value = _snapshot.value.copy(
            state = EngineStateUi.Cancelled,
            micActive = false,
            confirmation = null,
            seq = ++seqCounter,
        )
    }

    override fun respondConfirmation(requestId: Long, approved: Boolean) {
        if (approved) {
            emitCompleted("Send message to Sam", "Sent")
        } else {
            cancel()
        }
    }

    override fun pause() {
        _snapshot.value = _snapshot.value.copy(status = EngineStatusUi.Paused, seq = ++seqCounter)
    }

    override fun resume() {
        _snapshot.value = _snapshot.value.copy(status = EngineStatusUi.Ready, seq = ++seqCounter)
    }

    private fun emitState(state: EngineStateUi, cmd: String) {
        _snapshot.value = _snapshot.value.copy(
            state = state,
            task = TaskUi(
                taskId = "fake-task",
                command = cmd,
                targetApp = null,
                startedMs = 0L,
                finishedMs = null,
                steps = emptyList(),
                plannedTotal = null,
                result = null,
            ),
            seq = ++seqCounter,
        )
    }

    private fun emitCompleted(cmd: String, summary: String) {
        _snapshot.value = _snapshot.value.copy(
            state = EngineStateUi.Completed,
            confirmation = null,
            task = TaskUi(
                taskId = "fake-task",
                command = cmd,
                targetApp = null,
                startedMs = 0L,
                finishedMs = 300L,
                steps = emptyList(),
                plannedTotal = 1,
                result = TaskResultUi(OutcomeUi.Completed, summary, null),
            ),
            seq = ++seqCounter,
        )
    }
}

