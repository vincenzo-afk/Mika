package ai.mika.ui.nav

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import ai.mika.R
import ai.mika.data.SettingsState
import ai.mika.device.DeviceMetricsSnapshot
import ai.mika.device.PermissionStatus
import ai.mika.engine.ConfirmCategoryUi
import ai.mika.engine.EngineRepository
import ai.mika.engine.EngineStateUi
import ai.mika.ui.screens.activity.ActivityDetailScreen
import ai.mika.ui.screens.activity.ActivityScreen
import ai.mika.ui.screens.assistant.AssistantScreen
import ai.mika.ui.screens.diagnostics.AboutScreen
import ai.mika.ui.screens.diagnostics.DiagnosticsScreen
import ai.mika.ui.screens.diagnostics.MacroEditorScreen
import ai.mika.ui.screens.diagnostics.MacrosScreen
import ai.mika.ui.screens.diagnostics.PerformanceScreen
import ai.mika.ui.screens.diagnostics.TroubleshootingScreen
import ai.mika.ui.screens.execution.ConfirmationModalScreen
import ai.mika.ui.screens.execution.ExecutionScreen
import ai.mika.ui.screens.execution.ResultScreen
import ai.mika.ui.screens.models.ModelDetailScreen
import ai.mika.ui.screens.models.ModelInstallScreen
import ai.mika.ui.screens.models.ModelsScreen
import ai.mika.ui.screens.onboarding.OnboardingStepScreen
import ai.mika.ui.screens.onboarding.PermissionCenterScreen
import ai.mika.ui.screens.onboarding.PrivacyIntroScreen
import ai.mika.ui.screens.onboarding.SetupCompleteScreen
import ai.mika.ui.screens.onboarding.SplashScreen
import ai.mika.ui.screens.onboarding.WelcomeScreen
import ai.mika.ui.screens.security.ConfirmationPrefsScreen
import ai.mika.ui.screens.security.DenylistScreen
import ai.mika.ui.screens.security.PermissionDetailsScreen
import ai.mika.ui.screens.security.SecurityScreen
import ai.mika.ui.screens.settings.AiSettingsScreen
import ai.mika.ui.screens.settings.AutomationSettingsScreen
import ai.mika.ui.screens.settings.PrivacySettingsScreen
import ai.mika.ui.screens.settings.SettingsScreen
import ai.mika.ui.screens.settings.VoiceSettingsScreen
import ai.mika.ui.components.ConfirmCard
import ai.mika.ui.components.MicButton
import ai.mika.ui.components.MikaBottomBar
import ai.mika.ui.components.MikaCard
import ai.mika.ui.components.MikaOrb
import ai.mika.ui.components.MikaTopBar
import ai.mika.ui.components.StatusChip
import ai.mika.ui.components.StopButton
import ai.mika.ui.theme.MikaSpacing
import ai.mika.ui.theme.MikaTheme

private val BOTTOM_BAR_ROUTES = setOf(
    Routes.HOME,
    Routes.ASSISTANT,
    Routes.ACTIVITY,
    Routes.MODELS,
    Routes.SETTINGS,
)

@Composable
fun MikaNavHost(
    engine: EngineRepository,
    startDestination: String = Routes.HOME,
) {
    val navController = rememberNavController()
    val backStackEntry by navController.currentBackStackEntryAsState()
    val currentRoute = backStackEntry?.destination?.route
    val snapshot by engine.snapshot.collectAsStateWithLifecycle()

    Scaffold(
        containerColor = MikaTheme.colors.background,
        bottomBar = {
            if (currentRoute in BOTTOM_BAR_ROUTES) {
                MikaBottomBar(
                    currentRoute = currentRoute,
                    onNavigate = { route ->
                        navController.navigate(route) {
                            popUpTo(navController.graph.findStartDestination().id) {
                                saveState = true
                            }
                            launchSingleTop = true
                            restoreState = true
                        }
                    },
                )
            }
        },
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding),
        ) {
            val isRunning = snapshot.state in setOf(
                EngineStateUi.Executing,
                EngineStateUi.Verifying,
                EngineStateUi.AwaitingConfirmation,
            )
            if (isRunning) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = MikaSpacing.screenPadding, vertical = MikaSpacing.sm),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    StatusChip(
                        label = snapshot.task?.command ?: snapshot.state.name,
                        color = MikaTheme.colors.accent,
                    )
                    StopButton(onStop = { engine.cancel() })
                }
            }

            NavHost(
                navController = navController,
                startDestination = startDestination,
                modifier = Modifier.weight(1f),
            ) {
                composable(Routes.HOME) {
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .padding(MikaSpacing.screenPadding),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            StatusChip(
                                label = snapshot.mode.name,
                                color = MikaTheme.colors.info,
                            )
                            StatusChip(
                                label = "${snapshot.modelsLoaded}/${snapshot.modelsRequired}",
                                color = MikaTheme.colors.accent,
                            )
                        }

                        MikaOrb(
                            state = snapshot.state,
                            inputLevel = snapshot.inputLevel,
                        )

                        snapshot.confirmation?.let { conf ->
                            ConfirmCard(
                                confirmation = conf,
                                onApprove = { engine.respondConfirmation(conf.requestId, true) },
                                onReject = { engine.respondConfirmation(conf.requestId, false) },
                            )
                        }

                        MicButton(
                            listening = snapshot.micActive,
                            onClick = {
                                if (snapshot.micActive) {
                                    engine.cancel()
                                } else {
                                    engine.startListening()
                                }
                            },
                        )
                    }
                }

                composable(Routes.SPLASH) {
                    SplashScreen(
                        onboardingComplete = true,
                        onNavigateHome = {
                            navController.navigate(Routes.HOME) {
                                popUpTo(Routes.SPLASH) { inclusive = true }
                            }
                        },
                        onNavigateWelcome = {
                            navController.navigate(Routes.ONBOARDING_WELCOME) {
                                popUpTo(Routes.SPLASH) { inclusive = true }
                            }
                        },
                    )
                }

                composable(Routes.ASSISTANT) {
                    AssistantScreen(
                        snapshot = snapshot,
                        onSubmitText = { engine.submitText(it) },
                        onToggleMic = {
                            if (snapshot.micActive) {
                                engine.cancel()
                            } else {
                                engine.startListening()
                            }
                        },
                    )
                }

                composable(Routes.ASSISTANT_LISTENING) {
                    AssistantScreen(
                        snapshot = snapshot,
                        onSubmitText = { engine.submitText(it) },
                        onToggleMic = { engine.cancel() },
                    )
                }

                composable(Routes.ASSISTANT_PROCESSING) {
                    AssistantScreen(
                        snapshot = snapshot,
                        onSubmitText = { engine.submitText(it) },
                        onToggleMic = { engine.cancel() },
                    )
                }

                composable(Routes.EXECUTION) {
                    ExecutionScreen(
                        snapshot = snapshot,
                        onStop = { engine.cancel() },
                        onApprove = { engine.respondConfirmation(it, true) },
                        onReject = { engine.respondConfirmation(it, false) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.CONFIRMATION) {
                    ConfirmationModalScreen(
                        confirmation = snapshot.confirmation,
                        onApprove = { engine.respondConfirmation(it, true) },
                        onReject = { engine.respondConfirmation(it, false) },
                        onDismiss = { navController.popBackStack() },
                    )
                }

                composable(Routes.RESULT) {
                    ResultScreen(
                        task = snapshot.task,
                        onDone = { navController.popBackStack() },
                    )
                }

                composable(Routes.ACTIVITY) {
                    ActivityScreen(tasks = listOfNotNull(snapshot.task))
                }

                composable(Routes.ACTIVITY_DETAIL) { backStack ->
                    val taskId = backStack.arguments?.getString("taskId") ?: ""
                    ActivityDetailScreen(
                        taskId = taskId,
                        task = snapshot.task?.takeIf { it.taskId == taskId },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.MODELS) {
                    ModelsScreen(snapshot = snapshot)
                }

                composable(Routes.MODEL_DETAIL) { backStack ->
                    val modelId = backStack.arguments?.getString("modelId") ?: "whistle"
                    ModelDetailScreen(
                        modelId = modelId,
                        onInstallClick = { navController.navigate("models/$modelId/install") },
                        onVerifyClick = {},
                        onRemoveClick = {},
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.MODEL_INSTALL) { backStack ->
                    val modelId = backStack.arguments?.getString("modelId") ?: "whistle"
                    ModelInstallScreen(
                        modelId = modelId,
                        onPickFile = {},
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SECURITY) {
                    SecurityScreen(
                        mode = snapshot.mode,
                        perms = PermissionStatus(
                            micGranted = false,
                            a11yConnected = false,
                            notificationsGranted = false,
                            batteryExempt = false,
                            aapmEnabled = null,
                        ),
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS) {
                    SettingsScreen(onNavigate = { route -> navController.navigate(route) })
                }

                composable(Routes.SECURITY_PERMISSIONS) {
                    PermissionDetailsScreen(
                        perms = PermissionStatus(false, false, false, false, null),
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SECURITY_DENYLIST) {
                    DenylistScreen(
                        lockedPackages = listOf("ai.mika.assistant"),
                        defaultPackages = emptyList(),
                        userPackages = emptyList(),
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SECURITY_CONFIRMATIONS) {
                    ConfirmationPrefsScreen(
                        prefs = emptyMap(),
                        locked = setOf(
                            ConfirmCategoryUi.Payment,
                            ConfirmCategoryUi.Uninstall,
                            ConfirmCategoryUi.Password,
                            ConfirmCategoryUi.Permission,
                            ConfirmCategoryUi.FinancialApp,
                        ),
                        onToggle = { _, _ -> },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_VOICE) {
                    VoiceSettingsScreen(
                        state = SettingsState(),
                        onWakeChanged = {},
                        onSpokenChanged = {},
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_AI) {
                    AiSettingsScreen(
                        state = SettingsState(),
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_AUTOMATION) {
                    AutomationSettingsScreen(
                        state = SettingsState(),
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_PRIVACY) {
                    PrivacySettingsScreen(
                        state = SettingsState(),
                        onRedactChanged = {},
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_DIAGNOSTICS) {
                    DiagnosticsScreen(
                        snapshot = snapshot,
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_PERFORMANCE) {
                    PerformanceScreen(
                        metrics = DeviceMetricsSnapshot(null, null, null),
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_MACROS) {
                    MacrosScreen(onBack = { navController.popBackStack() })
                }

                composable(Routes.SETTINGS_MACRO_EDITOR) { backStack ->
                    val macroId = backStack.arguments?.getString("macroId") ?: "new"
                    MacroEditorScreen(
                        macroId = macroId,
                        onSave = { navController.popBackStack() },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.SETTINGS_ABOUT) {
                    AboutScreen(onBack = { navController.popBackStack() })
                }

                composable(Routes.SETTINGS_TROUBLESHOOTING) {
                    TroubleshootingScreen(onBack = { navController.popBackStack() })
                }

                composable(Routes.ONBOARDING_WELCOME) {
                    WelcomeScreen(onNext = { navController.navigate(Routes.ONBOARDING_PRIVACY) })
                }

                composable(Routes.ONBOARDING_PRIVACY) {
                    PrivacyIntroScreen(
                        onNext = { navController.navigate(Routes.ONBOARDING_PERMISSIONS) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_PERMISSIONS) {
                    PermissionCenterScreen(
                        status = PermissionStatus(
                            micGranted = false,
                            a11yConnected = false,
                            notificationsGranted = false,
                            batteryExempt = false,
                            aapmEnabled = null,
                        ),
                        onRequestMic = { navController.navigate(Routes.ONBOARDING_MIC) },
                        onOpenAccessibility = { navController.navigate(Routes.ONBOARDING_ACCESSIBILITY) },
                        onOpenNotifications = { navController.navigate(Routes.ONBOARDING_NOTIFICATIONS) },
                        onContinue = { navController.navigate(Routes.ONBOARDING_MODELS) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_MIC) {
                    OnboardingStepScreen(
                        title = "Microphone",
                        rationale = "Used for wake word detection and offline voice commands.",
                        granted = false,
                        primaryLabel = "Allow Microphone",
                        onPrimary = {},
                        onNext = { navController.navigate(Routes.ONBOARDING_ACCESSIBILITY) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_ACCESSIBILITY) {
                    OnboardingStepScreen(
                        title = "Accessibility",
                        rationale = stringResource(R.string.a11y_description),
                        granted = false,
                        primaryLabel = "Open Accessibility Settings",
                        onPrimary = {},
                        onNext = { navController.navigate(Routes.ONBOARDING_NOTIFICATIONS) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_NOTIFICATIONS) {
                    OnboardingStepScreen(
                        title = "Notifications",
                        rationale = "Shows a persistent indicator with a Stop button while Mika is active.",
                        granted = false,
                        primaryLabel = "Allow Notifications",
                        onPrimary = {},
                        onNext = { navController.navigate(Routes.ONBOARDING_BATTERY) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_BATTERY) {
                    OnboardingStepScreen(
                        title = "Battery Reliability",
                        rationale = "Exempting Mika from battery optimization prevents the OS from killing background listening.",
                        granted = false,
                        primaryLabel = "Open Battery Settings",
                        onPrimary = {},
                        onNext = { navController.navigate(Routes.ONBOARDING_MODELS) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_MODELS) {
                    OnboardingStepScreen(
                        title = "On-Device Models",
                        rationale = "Mika uses Whistle and Needle 3 locally on your phone.",
                        granted = snapshot.modelsLoaded >= snapshot.modelsRequired,
                        primaryLabel = "Manage Models",
                        onPrimary = { navController.navigate(Routes.MODELS) },
                        onNext = { navController.navigate(Routes.ONBOARDING_COMPLETE) },
                        onBack = { navController.popBackStack() },
                    )
                }

                composable(Routes.ONBOARDING_COMPLETE) {
                    SetupCompleteScreen(
                        onFinish = {
                            navController.navigate(Routes.HOME) {
                                popUpTo(Routes.ONBOARDING_WELCOME) { inclusive = true }
                            }
                        },
                    )
                }

                val wired = setOf(
                    Routes.HOME,
                    Routes.ASSISTANT,
                    Routes.EXECUTION,
                    Routes.RESULT,
                    Routes.ACTIVITY,
                    Routes.MODELS,
                    Routes.MODEL_DETAIL,
                    Routes.MODEL_INSTALL,
                    Routes.SECURITY,
                    Routes.SECURITY_PERMISSIONS,
                    Routes.SECURITY_DENYLIST,
                    Routes.SECURITY_CONFIRMATIONS,
                    Routes.SETTINGS,
                    Routes.SETTINGS_VOICE,
                    Routes.SETTINGS_AI,
                    Routes.SETTINGS_AUTOMATION,
                    Routes.SETTINGS_PRIVACY,
                    Routes.SETTINGS_DIAGNOSTICS,
                    Routes.SETTINGS_PERFORMANCE,
                    Routes.SETTINGS_MACROS,
                    Routes.SETTINGS_MACRO_EDITOR,
                    Routes.SETTINGS_ABOUT,
                    Routes.SETTINGS_TROUBLESHOOTING,
                    Routes.ONBOARDING_WELCOME,
                    Routes.ONBOARDING_PRIVACY,
                    Routes.ONBOARDING_PERMISSIONS,
                    Routes.ONBOARDING_COMPLETE,
                )
                Routes.ALL_37
                    .filterNot { it in wired || it in setOf(Routes.SPLASH, Routes.ASSISTANT_LISTENING, Routes.ASSISTANT_PROCESSING, Routes.CONFIRMATION, Routes.ACTIVITY_DETAIL, Routes.ONBOARDING_MIC, Routes.ONBOARDING_ACCESSIBILITY, Routes.ONBOARDING_NOTIFICATIONS, Routes.ONBOARDING_BATTERY, Routes.ONBOARDING_MODELS) }
                    .forEach { route ->
                        composable(route) {
                            StubScreen(
                                route = route,
                                onBack = { navController.popBackStack() },
                            )
                        }
                    }
            }
        }
    }
}

@Composable
private fun StubScreen(
    route: String,
    onBack: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize()) {
        MikaTopBar(title = route, onBack = onBack)
        Column(modifier = Modifier.padding(MikaSpacing.screenPadding)) {
            MikaCard {
                Text(
                    text = stringResource(R.string.not_implemented_stub),
                    color = MikaTheme.colors.textSecondary,
                )
                Spacer(modifier = Modifier.height(MikaSpacing.sm))
                Text(
                    text = route,
                    color = MikaTheme.colors.textPrimary,
                )
            }
        }
    }
}

