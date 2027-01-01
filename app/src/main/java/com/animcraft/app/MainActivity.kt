package com.animcraft.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.animcraft.app.ui.AnimcraftViewModel
import com.animcraft.app.ui.StudioTab
import com.animcraft.app.ui.screens.BridgeScreen
import com.animcraft.app.ui.screens.EditorScreen
import com.animcraft.app.ui.screens.HomeScreen
import com.animcraft.app.ui.screens.RoadmapScreen
import com.animcraft.app.ui.screens.SettingsScreen
import com.animcraft.app.ui.theme.AnimcraftTheme
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)
        )
        setContent {
            AnimcraftTheme {
                AnimcraftApp()
            }
        }
    }
}

@Composable
private fun AnimcraftApp(
    viewModel: AnimcraftViewModel = viewModel()
) {
    val uiState by viewModel.uiState.collectAsStateWithLifecycle()
    val snackbarHostState = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()

    BackHandler(enabled = uiState.selectedTab == StudioTab.EDITOR) {
        viewModel.selectTab(StudioTab.HOME)
    }

    BackHandler(enabled = uiState.selectedTab == StudioTab.SETTINGS) {
        viewModel.selectTab(StudioTab.HOME)
    }

    BackHandler(
        enabled = (uiState.selectedTab == StudioTab.BRIDGE) ||
            (uiState.selectedTab == StudioTab.ROADMAP && uiState.selectedStage == null)
    ) {
        viewModel.selectTab(StudioTab.SETTINGS)
    }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        containerColor = MaterialTheme.colorScheme.background,
        contentWindowInsets = WindowInsets.safeDrawing,
        snackbarHost = { SnackbarHost(hostState = snackbarHostState) }
    ) { innerPadding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
            contentAlignment = Alignment.TopCenter
        ) {
            Crossfade(
                targetState = uiState.selectedTab,
                animationSpec = tween(durationMillis = 200),
                label = "studio_destination_crossfade",
                modifier = Modifier
                    .fillMaxSize()
                    .then(
                        if (uiState.selectedTab == StudioTab.EDITOR) {
                            Modifier
                        } else {
                            Modifier.widthIn(max = 840.dp)
                        }
                    )
            ) { destination ->
                when (destination) {
                    StudioTab.HOME -> HomeScreen(
                        uiState = uiState,
                        onOpenEditor = { viewModel.selectTab(StudioTab.EDITOR) },
                        onOpenSettings = { viewModel.selectTab(StudioTab.SETTINGS) },
                        onNameChanged = viewModel::onNameChanged,
                        onFpsChanged = viewModel::onFpsChanged,
                        onWidthChanged = viewModel::onWidthChanged,
                        onHeightChanged = viewModel::onHeightChanged,
                        onApplyPreset = viewModel::applyCanvasPreset,
                        onValidate = viewModel::validateProjectMetadata,
                        onResetSample = viewModel::resetToSample
                    )

                    StudioTab.EDITOR -> EditorScreen(
                        onBack = { viewModel.selectTab(StudioTab.HOME) }
                    )

                    StudioTab.SETTINGS -> SettingsScreen(
                        uiState = uiState,
                        onBack = { viewModel.selectTab(StudioTab.HOME) },
                        onOpenBridge = { viewModel.selectTab(StudioTab.BRIDGE) },
                        onOpenRoadmap = { viewModel.selectTab(StudioTab.ROADMAP) },
                        onRunSelfTests = viewModel::runCoreSelfTests
                    )

                    StudioTab.ROADMAP -> RoadmapScreen(
                        uiState = uiState,
                        onFilterSelected = viewModel::selectRoadmapFilter,
                        onStageClicked = viewModel::openStageDetail,
                        onDismissStageDetail = viewModel::dismissStageDetail,
                        onBack = { viewModel.selectTab(StudioTab.SETTINGS) }
                    )

                    StudioTab.BRIDGE -> BridgeScreen(
                        uiState = uiState,
                        onCheckVersion = viewModel::checkBridgeVersion,
                        onShowMessage = { message ->
                            scope.launch { snackbarHostState.showSnackbar(message) }
                        },
                        onBack = { viewModel.selectTab(StudioTab.SETTINGS) }
                    )
                }
            }
        }
    }
}
