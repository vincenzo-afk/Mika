package ai.mika.service

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import androidx.core.content.ContextCompat
import ai.mika.MikaActivity
import ai.mika.R
import ai.mika.a11y.MikaAccessibilityService
import ai.mika.engine.EngineRepository
import ai.mika.engine.EngineSnapshotUi
import ai.mika.engine.EngineStateUi
import ai.mika.engine.StepStatusUi
import dagger.hilt.android.AndroidEntryPoint
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import javax.inject.Inject

/**
 * Foreground service hosting the Mika engine, live status notification (including Dynamic Island /
 * Live Alerts / Now Bar compatible progress metadata), and background execution (`docs/08`, `docs/16`).
 */
@AndroidEntryPoint
class MikaForegroundService : Service() {

    @Inject
    lateinit var engineRepository: EngineRepository

    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.Default)
    private var observerJob: Job? = null

    override fun onCreate() {
        super.onCreate()
        ensureChannel()
        observerJob = serviceScope.launch {
            engineRepository.snapshot.collectLatest { snap ->
                val mgr = getSystemService(NotificationManager::class.java) ?: return@collectLatest
                mgr.notify(NOTIFICATION_ID, buildNotification(snap))
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_CANCEL_TASK -> {
                engineRepository.cancel()
            }
        }

        val notification = buildNotification(engineRepository.snapshot.value)
        val hasMic = ContextCompat.checkSelfPermission(
            this,
            Manifest.permission.RECORD_AUDIO,
        ) == PackageManager.PERMISSION_GRANTED

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            val fgsType = if (hasMic) {
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
            } else {
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
            }
            startForeground(NOTIFICATION_ID, notification, fgsType)
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
        return START_STICKY
    }

    override fun onDestroy() {
        observerJob?.cancel()
        serviceScope.cancel()
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun ensureChannel() {
        val mgr = getSystemService(NotificationManager::class.java) ?: return
        val channel = NotificationChannel(
            CHANNEL_ID,
            "Mika Assistant Live Status",
            NotificationManager.IMPORTANCE_DEFAULT,
        ).apply {
            description = "Shows Mika background status, active tasks, and step progress"
            setShowBadge(false)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
        mgr.createNotificationChannel(channel)
    }

    private fun buildNotification(snap: EngineSnapshotUi): Notification {
        val openIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MikaActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val stopIntent = PendingIntent.getService(
            this,
            1,
            Intent(this, MikaForegroundService::class.java).setAction(ACTION_STOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val cancelIntent = PendingIntent.getService(
            this,
            2,
            Intent(this, MikaForegroundService::class.java).setAction(ACTION_CANCEL_TASK),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

        val a11yReady = MikaAccessibilityService.isConnected()
        val task = snap.task
        val isActive = snap.state != EngineStateUi.Idle &&
            snap.state != EngineStateUi.Completed &&
            snap.state != EngineStateUi.Failed &&
            snap.state != EngineStateUi.Cancelled

        val title = when {
            isActive && task != null -> "Mika • ${task.command}"
            snap.state == EngineStateUi.Listening -> "Mika • Listening..."
            !a11yReady -> "Mika • Enable Accessibility Control"
            else -> "Mika • Ready (${snap.mode.name})"
        }

        val currentStep = task?.steps?.lastOrNull { it.status == StepStatusUi.InProgress }
            ?: task?.steps?.lastOrNull()
        val doneSteps = task?.steps?.count { it.status == StepStatusUi.Done } ?: 0
        val totalSteps = task?.plannedTotal ?: task?.steps?.size ?: 0

        val body = when {
            isActive && currentStep != null -> "${snap.state.name}: ${currentStep.title}"
            isActive -> "State: ${snap.state.name}"
            task?.result != null -> task.result.summary
            !a11yReady -> "Tap to grant Accessibility permission so Mika can control your phone"
            else -> "Running in background • Tap to open"
        }

        val builder = Notification.Builder(this, CHANNEL_ID)
            .setContentTitle(title)
            .setContentText(body)
            .setSmallIcon(android.R.drawable.ic_btn_speak_now)
            .setContentIntent(openIntent)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setVisibility(Notification.VISIBILITY_PUBLIC)
            .setCategory(if (isActive) Notification.CATEGORY_PROGRESS else Notification.CATEGORY_SERVICE)
            .setStyle(Notification.BigTextStyle().bigText(body))

        if (isActive && totalSteps > 0) {
            builder.setProgress(totalSteps, doneSteps.coerceAtMost(totalSteps), false)
        } else if (isActive) {
            builder.setProgress(0, 0, true)
        }

        if (isActive) {
            builder.addAction(
                Notification.Action.Builder(
                    null,
                    "Cancel",
                    cancelIntent,
                ).build(),
            )
        }

        builder.addAction(
            Notification.Action.Builder(
                null,
                getString(R.string.stop_action),
                stopIntent,
            ).build(),
        )

        return builder.build()
    }

    companion object {
        const val CHANNEL_ID = "mika_engine_live"
        const val NOTIFICATION_ID = 1001
        const val ACTION_STOP = "ai.mika.action.STOP"
        const val ACTION_CANCEL_TASK = "ai.mika.action.CANCEL_TASK"
    }
}

