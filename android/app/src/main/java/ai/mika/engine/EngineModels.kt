package ai.mika.engine

import androidx.compose.runtime.Immutable

enum class EngineStatusUi {
    Initializing,
    Ready,
    Paused,
    Error,
}

enum class ModeUi {
    Full,
    Deterministic,
    VoiceOnly,
}

enum class EngineStateUi {
    Idle,
    WakeDetected,
    Listening,
    Transcribing,
    Understanding,
    Planning,
    Observing,
    Executing,
    Verifying,
    AwaitingConfirmation,
    Completed,
    Failed,
    Cancelled,
}

enum class StepStatusUi {
    Pending,
    InProgress,
    Done,
    Failed,
    WaitingUser,
    Skipped,
}

enum class OutcomeUi {
    Completed,
    Failed,
    Cancelled,
}

enum class ConfirmCategoryUi {
    Send,
    Payment,
    Delete,
    Uninstall,
    Password,
    Permission,
    PublicPost,
    FinancialApp,
}

@Immutable
data class StepUi(
    val index: Int,
    val title: String,
    val status: StepStatusUi,
    val detail: String? = null,
    val durationMs: Int? = null,
)

@Immutable
data class TaskResultUi(
    val outcome: OutcomeUi,
    val summary: String,
    val failureCode: Int? = null,
)

@Immutable
data class TaskUi(
    val taskId: String,
    val command: String,
    val targetApp: String?,
    val startedMs: Long,
    val finishedMs: Long?,
    val steps: List<StepUi>,
    val plannedTotal: Int?,
    val result: TaskResultUi?,
)

@Immutable
data class ConfirmationUi(
    val requestId: Long,
    val category: ConfirmCategoryUi,
    val actionText: String,
    val targetApp: String,
    val content: String?,
    val reason: String,
    val expiresMs: Long,
)

@Immutable
data class EngineSnapshotUi(
    val status: EngineStatusUi,
    val mode: ModeUi,
    val state: EngineStateUi,
    val task: TaskUi?,
    val micActive: Boolean,
    val inputLevel: Float?,
    val modelsLoaded: Int,
    val modelsRequired: Int,
    val confirmation: ConfirmationUi?,
    val seq: Long,
)

