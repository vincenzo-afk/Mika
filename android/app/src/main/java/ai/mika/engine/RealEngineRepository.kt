package ai.mika.engine

import ai.mika.device.SystemActions

import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer
import android.util.DisplayMetrics
import android.util.Log
import android.view.WindowManager
import ai.mika.BuildConfig
import ai.mika.a11y.ActionExecutor
import ai.mika.a11y.MikaAccessibilityService
import ai.mika.a11y.TreeSnapshotter
import ai.mika.audio.AudioCapture
import ai.mika.device.AdvancedProtection
import ai.mika.device.AppCatalog
import ai.mika.device.PermissionStatusRepository
import ai.mika.tts.Speaker
import ai.mika.vision.ScreenshotProvider
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import uniffi.mika_ffi.FfiActuator
import uniffi.mika_ffi.FfiAppCatalog
import uniffi.mika_ffi.FfiBackendPref
import uniffi.mika_ffi.FfiConfirmCategory
import uniffi.mika_ffi.FfiConfirmPrefs
import uniffi.mika_ffi.FfiConfirmationView
import uniffi.mika_ffi.FfiDeviceInfo
import uniffi.mika_ffi.FfiEngineConfig
import uniffi.mika_ffi.FfiEngineListener
import uniffi.mika_ffi.FfiEngineSnapshot
import uniffi.mika_ffi.FfiEngineState
import uniffi.mika_ffi.FfiEngineStatus
import uniffi.mika_ffi.FfiObserver
import uniffi.mika_ffi.FfiOperatingMode
import uniffi.mika_ffi.FfiOutcome
import uniffi.mika_ffi.FfiSpeaker
import uniffi.mika_ffi.FfiStepStatus
import uniffi.mika_ffi.FfiTaskSummary
import uniffi.mika_ffi.FfiVisionMode
import uniffi.mika_ffi.MikaEngineHandle
import uniffi.mika_ffi.ffiVersion
import java.io.File
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class RealEngineRepository @Inject constructor(
    @ApplicationContext private val context: Context,
    private val appCatalog: AppCatalog,
    private val perms: PermissionStatusRepository,
) : EngineRepository {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private val speaker = Speaker(context)

    private val _snapshot = MutableStateFlow(
        EngineSnapshotUi(
            status = EngineStatusUi.Initializing,
            mode = ModeUi.Deterministic,
            state = EngineStateUi.Idle,
            task = null,
            micActive = false,
            inputLevel = null,
            modelsLoaded = 0,
            modelsRequired = 2,
            confirmation = null,
            seq = 0L,
        ),
    )
    override val snapshot: StateFlow<EngineSnapshotUi> = _snapshot.asStateFlow()

    private val _events = MutableSharedFlow<EngineEventUi>(extraBufferCapacity = 32)
    override val events: Flow<EngineEventUi> = _events.asSharedFlow()

    private var handle: MikaEngineHandle? = null

    /** Completes once the engine exists, so commands issued during startup are not dropped. */
    private val engineReady = CompletableDeferred<MikaEngineHandle>()
    private var speechRecognizer: SpeechRecognizer? = null
    private val systemActions = SystemActions(
        context = { MikaAccessibilityService.current() ?: context },
        say = {
            speaker.say(it)
            _events.tryEmit(EngineEventUi.Spoke(it))
        },
    )

    private val audioCapture = AudioCapture { frame ->
        // Half-duplex: while Mika talks, the mic would hear Mika and answer itself.
        val heard = if (speaker.isSpeaking()) ShortArray(frame.size) else frame
        handle?.pushAudio(heard.toList())
    }

    init {
        scope.launch {
            runCatching {
                check(ffiVersion().toInt() == BuildConfig.FFI_VERSION) {
                    "FFI version mismatch"
                }
                // Bundled weights must be on disk before the engine picks its planner backend.
                BundledModelInstaller.installSync(context)
                val modelsDir = File(context.filesDir, "models").apply { mkdirs() }.absolutePath
                val tracesDir = File(context.filesDir, "traces").apply { mkdirs() }.absolutePath
                val macrosDir = File(context.filesDir, "macros").apply { mkdirs() }.absolutePath

                val cfg = FfiEngineConfig(
                    modelsDir = modelsDir,
                    tracesDir = tracesDir,
                    macrosDir = macrosDir,
                    wakeEnabled = true,
                    wakeSensitivity = 0.5f,
                    wakePhrase = "hey mika",
                    spokenResponses = true,
                    earcon = true,
                    visionMode = FfiVisionMode.AUTO,
                    judgeEnabled = true,
                    judgeThreshold = 0.6f,
                    backendPref = FfiBackendPref.AUTO,
                    lazyLoadModels = false,
                    maxSteps = 15u,
                    stepTimeoutMs = 8000u,
                    taskTimeoutMs = 90000u,
                    confirmationTimeoutMs = 30000u,
                    loopDetection = true,
                    retryMax = 1u,
                    confirm = FfiConfirmPrefs(
                        send = true,
                        payment = true,
                        delete = true,
                        uninstall = true,
                        password = true,
                        permission = true,
                        publicPost = true,
                        financialApp = true,
                    ),
                    lockedCategories = listOf(
                        FfiConfirmCategory.PAYMENT,
                        FfiConfirmCategory.UNINSTALL,
                        FfiConfirmCategory.PASSWORD,
                        FfiConfirmCategory.PERMISSION,
                        FfiConfirmCategory.FINANCIAL_APP,
                    ),
                    appDenylist = emptyList(),
                    traceEnabled = true,
                    traceRetentionDays = 30u,
                    redactText = true,
                    debugLogging = BuildConfig.DEBUG,
                )

                val listener = object : FfiEngineListener {
                    override fun onSnapshot(snapshot: FfiEngineSnapshot) {
                        _snapshot.value = snapshot.toUi()
                    }

                    // The engine already voiced this through FfiSpeaker; only surface it.
                    override fun onSpoke(text: String) {
                        _events.tryEmit(EngineEventUi.Spoke(text))
                    }

                    override fun onHeard(text: String) {
                        Log.i(TAG, "Heard: '$text'")
                        _events.tryEmit(EngineEventUi.Heard(text))
                    }

                    override fun onTaskFinished(summary: FfiTaskSummary) {
                        _events.tryEmit(
                            EngineEventUi.TaskFinished(
                                taskId = summary.taskId,
                                outcome = summary.outcome.toUi(),
                            ),
                        )
                    }
                }

                val apps = object : FfiAppCatalog {
                    override fun resolvePackage(name: String): String? =
                        appCatalog.resolve(name)?.packageName
                }

                val device = object : FfiDeviceInfo {
                    override fun aapmEnabled(): Boolean? = AdvancedProtection.isEnabled(context)
                    override fun a11yConnected(): Boolean = MikaAccessibilityService.isConnected()
                    override fun micAvailable(): Boolean = perms.status.value.micGranted
                }

                val executor = ActionExecutor()
                val wm = context.getSystemService(Context.WINDOW_SERVICE) as WindowManager
                val actuator = object : FfiActuator {
                    override fun openApp(packageName: String): Boolean {
                        val pkg = if (context.packageManager.getLaunchIntentForPackage(packageName) != null) {
                            packageName
                        } else {
                            appCatalog.resolve(packageName)?.packageName ?: packageName
                        }
                        val intent = context.packageManager.getLaunchIntentForPackage(pkg)
                            ?: return false
                        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        context.startActivity(intent)
                        return true
                    }

                    override fun back(): Boolean = executor.performGlobalBack() == ActionExecutor.Result.Ok
                    override fun home(): Boolean = executor.performGlobalHome() == ActionExecutor.Result.Ok
                    override fun recents(): Boolean = executor.performGlobalRecents() == ActionExecutor.Result.Ok
                    override fun openNotifications(): Boolean =
                        executor.performOpenNotifications() == ActionExecutor.Result.Ok

                    override fun openQuickSettings(): Boolean =
                        executor.performOpenQuickSettings() == ActionExecutor.Result.Ok

                    override fun tapXy(x: Int, y: Int): Boolean =
                        executor.tapXy(x.toFloat(), y.toFloat()) == ActionExecutor.Result.Ok

                    override fun longPressXy(x: Int, y: Int): Boolean =
                        executor.longPressXy(x.toFloat(), y.toFloat()) == ActionExecutor.Result.Ok

                    override fun typeText(x: Int?, y: Int?, text: String, submit: Boolean): Boolean {
                        if (x != null && y != null) {
                            executor.tapXy(x.toFloat(), y.toFloat())
                            Thread.sleep(150)
                        }
                        return executor.setText(null, text, submit) == ActionExecutor.Result.Ok
                    }

                    override fun scroll(direction: String): Boolean {
                        val dm = DisplayMetrics()
                        @Suppress("DEPRECATION")
                        wm.defaultDisplay.getMetrics(dm)
                        val w = dm.widthPixels.toFloat()
                        val h = dm.heightPixels.toFloat()
                        return when (direction.lowercase()) {
                            "up" -> executor.swipe(w / 2f, h * 0.30f, w / 2f, h * 0.75f, 350L)
                            "left" -> executor.swipe(w * 0.80f, h / 2f, w * 0.20f, h / 2f, 350L)
                            "right" -> executor.swipe(w * 0.20f, h / 2f, w * 0.80f, h / 2f, 350L)
                            else -> executor.swipe(w / 2f, h * 0.75f, w / 2f, h * 0.30f, 350L)
                        } == ActionExecutor.Result.Ok
                    }

                    override fun swipe(x1: Int, y1: Int, x2: Int, y2: Int, ms: UInt): Boolean =
                        executor.swipe(
                            x1.toFloat(),
                            y1.toFloat(),
                            x2.toFloat(),
                            y2.toFloat(),
                            ms.toLong(),
                        ) == ActionExecutor.Result.Ok

                    override fun system(commandJson: String): Boolean = systemActions.run(commandJson)

                    override fun openUrl(url: String): Boolean =
                        executor.openUrl(url) == ActionExecutor.Result.Ok

                    override fun drag(x1: Int, y1: Int, x2: Int, y2: Int): Boolean =
                        executor.drag(x1.toFloat(), y1.toFloat(), x2.toFloat(), y2.toFloat()) ==
                            ActionExecutor.Result.Ok
                }

                // FfiObserver: bridges Android AccessibilityService tree + screenshots to Rust
                val obs = object : FfiObserver {
                    override fun captureUiJson(): String? = runCatching { captureUi() }
                        .onFailure {
                            Log.e(TAG, "UI capture failed", it)
                            if (BuildConfig.DEBUG) {
                                File(context.filesDir, "capture_error.txt").writeText(it.stackTraceToString())
                            }
                        }
                        .getOrNull()

                    private fun captureUi(): String? {
                        val svc = MikaAccessibilityService.current()
                        if (svc == null) {
                            if (BuildConfig.DEBUG) File(context.filesDir, "capture_error.txt").writeText("service null")
                            return null
                        }
                        // During app transitions Android briefly reports no active window.
                        // Called on the engine's worker thread, so a short wait is safe here.
                        var root = svc.appRoot()
                        var attempts = 0
                        while (root == null && attempts < UI_CAPTURE_RETRIES) {
                            Thread.sleep(UI_CAPTURE_RETRY_MS)
                            root = svc.appRoot()
                            attempts++
                        }
                        if (root == null) return null
                        val dm = DisplayMetrics()
                        @Suppress("DEPRECATION")
                        wm.defaultDisplay.getMetrics(dm)
                        val dto = TreeSnapshotter.capture(root, dm.widthPixels, dm.heightPixels)
                            ?: return null
                        return rawUiTreeToJson(dto)
                    }

                    override fun captureScreenshotPng(): ByteArray? {
                        return when (val r = ScreenshotProvider.capture()) {
                            is ScreenshotProvider.Result.Ok -> r.pngBytes
                            else -> null
                        }
                    }

                    override fun foregroundPackage(): String {
                        val svc = MikaAccessibilityService.current() ?: return ""
                        return svc.appRoot()?.packageName?.toString() ?: ""
                    }
                }

                // FfiSpeaker: bridges Rust TTS requests to Android TTS
                val spk = object : FfiSpeaker {
                    override fun say(text: String) = speaker.say(text)
                    override fun stop() = speaker.stop()
                }

                val created = MikaEngineHandle(cfg, listener, apps, device, actuator, obs, spk)
                handle = created
                engineReady.complete(created)
                val snap = created.snapshot().toUi()
                _snapshot.value = snap
                Log.i(TAG, "MikaEngine initialized: status=${snap.status} mode=${snap.mode} models=${snap.modelsLoaded}/${snap.modelsRequired}")
                // Hands-free "hey Mika": keep the mic stream flowing to the speech model
                // whenever permission is (or later becomes) granted.
                scope.launch {
                    perms.status.collect { if (it.micGranted) startWakeListening() }
                }
            }.onFailure { err ->
                Log.e(TAG, "MikaEngine init failed", err)
                engineReady.completeExceptionally(err)
                _snapshot.value = _snapshot.value.copy(status = EngineStatusUi.Error)
            }
        }
    }

    override fun startListening() {
        Log.i(TAG, "startListening() micGranted=${perms.status.value.micGranted}")
        scope.launch { handle?.startListening() }
        if (!perms.status.value.micGranted) {
            speaker.say("Please grant microphone permission")
            return
        }
        // SpeechRecognizer needs the microphone to itself; wake listening resumes after.
        audioCapture.stop()
        startSpeechRecognizer(preferOnDevice = true)
    }

    private fun startWakeListening() {
        if (handle == null || !perms.status.value.micGranted || speechRecognizer != null) return
        if (audioCapture.start()) Log.i(TAG, "Wake listening started")
    }

    private fun finishRecognizer() {
        speechRecognizer?.destroy()
        speechRecognizer = null
        startWakeListening()
    }

    private fun startSpeechRecognizer(preferOnDevice: Boolean) {
        scope.launch(Dispatchers.Main) {
            runCatching {
                speechRecognizer?.destroy()
                val useOnDevice = preferOnDevice &&
                    Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
                    SpeechRecognizer.isOnDeviceRecognitionAvailable(context)
                Log.i(TAG, "Starting SpeechRecognizer useOnDevice=$useOnDevice")
                val recognizer = if (useOnDevice) {
                    SpeechRecognizer.createOnDeviceSpeechRecognizer(context)
                } else {
                    SpeechRecognizer.createSpeechRecognizer(context)
                }
                speechRecognizer = recognizer
                recognizer.setRecognitionListener(
                    object : RecognitionListener {
                        override fun onReadyForSpeech(params: Bundle?) {
                            Log.d(TAG, "SpeechRecognizer ready")
                        }
                        override fun onBeginningOfSpeech() {
                            Log.d(TAG, "SpeechRecognizer speech began")
                        }
                        override fun onRmsChanged(rmsdB: Float) {
                            val lvl = ((rmsdB + 2f) / 12f).coerceIn(0f, 1f)
                            _snapshot.value = _snapshot.value.copy(inputLevel = lvl)
                        }
                        override fun onBufferReceived(buffer: ByteArray?) {}
                        override fun onEndOfSpeech() {
                            Log.d(TAG, "SpeechRecognizer speech ended")
                        }
                        override fun onError(error: Int) {
                            Log.w(TAG, "SpeechRecognizer error=$error useOnDevice=$useOnDevice")
                            if (useOnDevice && (error == 12 || error == 5 || error == 8)) {
                                startSpeechRecognizer(preferOnDevice = false)
                            } else {
                                handle?.cancel()
                                finishRecognizer()
                            }
                        }
                        override fun onResults(results: Bundle?) {
                            val spoken = results
                                ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                                ?.firstOrNull()
                                ?.trim()
                            Log.i(TAG, "SpeechRecognizer result='$spoken'")
                            if (!spoken.isNullOrEmpty()) {
                                submitText(spoken)
                            } else {
                                handle?.cancel()
                            }
                            finishRecognizer()
                        }
                        override fun onPartialResults(partialResults: Bundle?) {}
                        override fun onEvent(eventType: Int, params: Bundle?) {}
                    },
                )
                val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                    putExtra(
                        RecognizerIntent.EXTRA_LANGUAGE_MODEL,
                        RecognizerIntent.LANGUAGE_MODEL_FREE_FORM,
                    )
                    if (useOnDevice) {
                        putExtra(RecognizerIntent.EXTRA_PREFER_OFFLINE, true)
                    }
                    putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true)
                }
                recognizer.startListening(intent)
            }.onFailure { err ->
                Log.e(TAG, "SpeechRecognizer launch failed", err)
                audioCapture.start()
            }
        }
    }

    override fun submitText(text: String) {
        Log.i(TAG, "submitText('$text') handlePresent=${handle != null}")
        scope.launch {
            runCatching { engineReady.await() }
                .onSuccess { it.submitText(text) }
                .onFailure { Log.w(TAG, "submitText dropped: engine failed to start", it) }
        }
    }

    override fun cancel() {
        scope.launch(Dispatchers.Main) {
            runCatching {
                speechRecognizer?.stopListening()
                speechRecognizer?.destroy()
                speechRecognizer = null
                startWakeListening()
            }
        }
        speaker.stop()
        scope.launch { handle?.cancel() }
    }

    override fun respondConfirmation(requestId: Long, approved: Boolean) {
        scope.launch { handle?.respondConfirmation(requestId.toULong(), approved) }
    }

    override fun pause() {
        scope.launch { handle?.pause() }
    }

    override fun resume() {
        scope.launch { handle?.resume() }
    }

    companion object {
        private const val TAG = "MikaEngine"
        private const val UI_CAPTURE_RETRIES = 10
        private const val UI_CAPTURE_RETRY_MS = 100L
    }
}

/**
 * Serialises [ai.mika.a11y.RawUiTreeDto] to the JSON format expected by `mika-pruner::RawUiTree`.
 * Field names follow the Rust `serde` snake_case convention.
 */
private fun rawUiTreeToJson(dto: ai.mika.a11y.RawUiTreeDto): String {
    val nodes = JSONArray()
    for (n in dto.nodes) {
        val obj = JSONObject()
        obj.put("idx", n.idx)
        obj.put("parent", n.parent)
        obj.put("class_name", n.className)
        obj.put("package", n.packageName)
        obj.put("text", n.text)
        obj.put("content_desc", n.contentDesc)
        obj.put("hint", n.hint)
        obj.put("view_id", n.viewId)
        obj.put("bounds", JSONArray(n.bounds.toTypedArray()))
        obj.put("clickable", n.clickable)
        obj.put("long_clickable", n.longClickable)
        obj.put("scrollable", n.scrollable)
        obj.put("editable", n.editable)
        obj.put("checkable", n.checkable)
        obj.put("checked", n.checked)
        obj.put("enabled", n.enabled)
        obj.put("focused", n.focused)
        obj.put("visible", n.visible)
        obj.put("password", n.password)
        nodes.put(obj)
    }
    val root = JSONObject()
    root.put("nodes", nodes)
    root.put("screen_w", dto.screenW)
    root.put("screen_h", dto.screenH)
    root.put("package", dto.packageName)
    root.put("ts_ms", dto.tsMs)
    return root.toString()
}

private fun FfiEngineSnapshot.toUi(): EngineSnapshotUi = EngineSnapshotUi(
    status = when (status) {
        is FfiEngineStatus.Initializing -> EngineStatusUi.Initializing
        is FfiEngineStatus.Ready -> EngineStatusUi.Ready
        is FfiEngineStatus.Paused -> EngineStatusUi.Paused
        is FfiEngineStatus.Error -> EngineStatusUi.Error
    },
    mode = when (mode) {
        FfiOperatingMode.FULL -> ModeUi.Full
        FfiOperatingMode.DETERMINISTIC -> ModeUi.Deterministic
        FfiOperatingMode.VOICE_ONLY -> ModeUi.VoiceOnly
    },
    state = when (state) {
        FfiEngineState.IDLE -> EngineStateUi.Idle
        FfiEngineState.WAKE_DETECTED -> EngineStateUi.WakeDetected
        FfiEngineState.LISTENING -> EngineStateUi.Listening
        FfiEngineState.TRANSCRIBING -> EngineStateUi.Transcribing
        FfiEngineState.UNDERSTANDING -> EngineStateUi.Understanding
        FfiEngineState.PLANNING -> EngineStateUi.Planning
        FfiEngineState.OBSERVING -> EngineStateUi.Observing
        FfiEngineState.EXECUTING -> EngineStateUi.Executing
        FfiEngineState.VERIFYING -> EngineStateUi.Verifying
        FfiEngineState.AWAITING_CONFIRMATION -> EngineStateUi.AwaitingConfirmation
        FfiEngineState.COMPLETED -> EngineStateUi.Completed
        FfiEngineState.FAILED -> EngineStateUi.Failed
        FfiEngineState.CANCELLED -> EngineStateUi.Cancelled
    },
    task = task?.let { t ->
        TaskUi(
            taskId = t.taskId,
            command = t.command,
            targetApp = t.targetApp,
            startedMs = t.startedMs.toLong(),
            finishedMs = t.finishedMs?.toLong(),
            steps = t.steps.map { s ->
                StepUi(
                    index = s.index.toInt(),
                    title = s.title,
                    status = when (s.status) {
                        FfiStepStatus.PENDING -> StepStatusUi.Pending
                        FfiStepStatus.IN_PROGRESS -> StepStatusUi.InProgress
                        FfiStepStatus.DONE -> StepStatusUi.Done
                        FfiStepStatus.FAILED -> StepStatusUi.Failed
                        FfiStepStatus.WAITING_USER -> StepStatusUi.WaitingUser
                        FfiStepStatus.SKIPPED -> StepStatusUi.Skipped
                    },
                    detail = s.detail,
                    durationMs = s.durationMs?.toInt(),
                )
            },
            plannedTotal = t.plannedTotal?.toInt(),
            result = t.result?.let { r ->
                TaskResultUi(
                    outcome = r.outcome.toUi(),
                    summary = r.summary,
                    failureCode = null,
                )
            },
        )
    },
    micActive = micActive,
    inputLevel = inputLevel,
    modelsLoaded = modelsLoaded.toInt(),
    modelsRequired = modelsRequired.toInt(),
    confirmation = confirmation?.toUi(),
    seq = seq.toLong(),
)

private fun FfiOutcome.toUi(): OutcomeUi = when (this) {
    FfiOutcome.COMPLETED -> OutcomeUi.Completed
    FfiOutcome.FAILED -> OutcomeUi.Failed
    FfiOutcome.CANCELLED -> OutcomeUi.Cancelled
}

private fun FfiConfirmationView.toUi(): ConfirmationUi = ConfirmationUi(
    requestId = requestId.toLong(),
    category = when (category) {
        FfiConfirmCategory.SEND -> ConfirmCategoryUi.Send
        FfiConfirmCategory.PAYMENT -> ConfirmCategoryUi.Payment
        FfiConfirmCategory.DELETE -> ConfirmCategoryUi.Delete
        FfiConfirmCategory.UNINSTALL -> ConfirmCategoryUi.Uninstall
        FfiConfirmCategory.PASSWORD -> ConfirmCategoryUi.Password
        FfiConfirmCategory.PERMISSION -> ConfirmCategoryUi.Permission
        FfiConfirmCategory.PUBLIC_POST -> ConfirmCategoryUi.PublicPost
        FfiConfirmCategory.FINANCIAL_APP -> ConfirmCategoryUi.FinancialApp
    },
    actionText = actionText,
    targetApp = targetApp,
    content = content,
    reason = reason,
    expiresMs = expiresMs.toLong(),
)
