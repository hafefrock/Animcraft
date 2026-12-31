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
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AltRoute
import androidx.compose.material.icons.filled.Brush
import androidx.compose.material.icons.filled.Animation
import androidx.compose.material.icons.filled.Memory
import androidx.compose.material.icons.outlined.AltRoute
import androidx.compose.material.icons.outlined.Brush
import androidx.compose.material.icons.outlined.Animation
import androidx.compose.material.icons.outlined.Memory
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.NavigationRailItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.animcraft.app.ui.AnimcraftViewModel
import com.animcraft.app.ui.StudioTab
import com.animcraft.app.ui.screens.BridgeScreen
import com.animcraft.app.ui.screens.EditorScreen
import com.animcraft.app.ui.screens.ProjectScreen
import com.animcraft.app.ui.screens.RoadmapScreen
import com.animcraft.app.ui.theme.AnimcraftTheme
import kotlinx.coroutines.launch

private data class NavDestination(
    val tab: StudioTab,
    val labelRes: Int,
    val selectedIcon: ImageVector,
    val unselectedIcon: ImageVector,
    val testTag: String
)

private val studioDestinations = listOf(
    NavDestination(
        tab = StudioTab.EDITOR,
        labelRes = R.string.nav_editor,
        selectedIcon = Icons.Filled.Brush,
        unselectedIcon = Icons.Outlined.Brush,
        testTag = "nav_editor_tab"
    ),
    NavDestination(
        tab = StudioTab.PROYEK,
        labelRes = R.string.nav_project,
        selectedIcon = Icons.Filled.Animation,
        unselectedIcon = Icons.Outlined.Animation,
        testTag = "nav_project_tab"
    ),
    NavDestination(
        tab = StudioTab.ROADMAP,
        labelRes = R.string.nav_roadmap,
        selectedIcon = Icons.Filled.AltRoute,
        unselectedIcon = Icons.Outlined.AltRoute,
        testTag = "nav_roadmap_tab"
    ),
    NavDestination(
        tab = StudioTab.BRIDGE,
        labelRes = R.string.nav_bridge,
        selectedIcon = Icons.Filled.Memory,
        unselectedIcon = Icons.Outlined.Memory,
        testTag = "nav_bridge_tab"
    )
)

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
        viewModel.selectTab(StudioTab.PROYEK)
    }

    BackHandler(enabled = uiState.selectedTab != StudioTab.EDITOR && uiState.selectedTab != StudioTab.PROYEK && uiState.selectedStage == null) {
        viewModel.selectTab(StudioTab.PROYEK)
    }

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val useRail = maxWidth >= 600.dp

        Scaffold(
            modifier = Modifier.fillMaxSize(),
            containerColor = MaterialTheme.colorScheme.background,
            contentWindowInsets = WindowInsets.safeDrawing,
            snackbarHost = { SnackbarHost(hostState = snackbarHostState) },
            bottomBar = {
                if (!useRail && uiState.selectedTab != StudioTab.EDITOR) {
                    NavigationBar(
                        containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                        tonalElevation = 0.dp
                    ) {
                        studioDestinations.forEach { destination ->
                            val selected = uiState.selectedTab == destination.tab
                            val label = stringResource(destination.labelRes)
                            NavigationBarItem(
                                selected = selected,
                                onClick = { viewModel.selectTab(destination.tab) },
                                icon = {
                                    Icon(
                                        imageVector = if (selected) destination.selectedIcon else destination.unselectedIcon,
                                        contentDescription = label
                                    )
                                },
                                label = {
                                    Text(
                                        text = label,
                                        style = MaterialTheme.typography.labelLarge
                                    )
                                },
                                colors = NavigationBarItemDefaults.colors(
                                    selectedIconColor = MaterialTheme.colorScheme.onPrimaryContainer,
                                    selectedTextColor = MaterialTheme.colorScheme.primary,
                                    indicatorColor = MaterialTheme.colorScheme.primaryContainer,
                                    unselectedIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
                                    unselectedTextColor = MaterialTheme.colorScheme.onSurfaceVariant
                                ),
                                modifier = Modifier.testTag(destination.testTag)
                            )
                        }
                    }
                }
            }
        ) { innerPadding ->
            Row(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
            ) {
                if (useRail && uiState.selectedTab != StudioTab.EDITOR) {
                    NavigationRail(
                        containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
                        modifier = Modifier.fillMaxHeight()
                    ) {
                        Spacer(modifier = Modifier.weight(1f))
                        studioDestinations.forEach { destination ->
                            val selected = uiState.selectedTab == destination.tab
                            val label = stringResource(destination.labelRes)
                            NavigationRailItem(
                                selected = selected,
                                onClick = { viewModel.selectTab(destination.tab) },
                                icon = {
                                    Icon(
                                        imageVector = if (selected) destination.selectedIcon else destination.unselectedIcon,
                                        contentDescription = label
                                    )
                                },
                                label = { Text(text = label) },
                                colors = NavigationRailItemDefaults.colors(
                                    selectedIconColor = MaterialTheme.colorScheme.onPrimaryContainer,
                                    selectedTextColor = MaterialTheme.colorScheme.primary,
                                    indicatorColor = MaterialTheme.colorScheme.primaryContainer,
                                    unselectedIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
                                    unselectedTextColor = MaterialTheme.colorScheme.onSurfaceVariant
                                ),
                                modifier = Modifier.testTag(destination.testTag)
                            )
                        }
                        Spacer(modifier = Modifier.weight(1f))
                    }
                }

                Box(
                    modifier = Modifier.fillMaxSize(),
                    contentAlignment = Alignment.TopCenter
                ) {
                    Crossfade(
                        targetState = uiState.selectedTab,
                        animationSpec = tween(durationMillis = 200),
                        label = "studio_tab_crossfade",
                        modifier = Modifier
                            .fillMaxSize()
                            .widthIn(max = 840.dp)
                    ) { tab ->
                        when (tab) {
                            StudioTab.EDITOR -> EditorScreen(onBack = { viewModel.selectTab(StudioTab.PROYEK) })

                            StudioTab.PROYEK -> ProjectScreen(
                                uiState = uiState,
                                onNameChanged = viewModel::onNameChanged,
                                onFpsChanged = viewModel::onFpsChanged,
                                onWidthChanged = viewModel::onWidthChanged,
                                onHeightChanged = viewModel::onHeightChanged,
                                onApplyPreset = viewModel::applyCanvasPreset,
                                onValidate = viewModel::validateProjectMetadata,
                                onResetSample = viewModel::resetToSample,
                                onRunSelfTests = viewModel::runCoreSelfTests
                            )

                            StudioTab.ROADMAP -> RoadmapScreen(
                                uiState = uiState,
                                onFilterSelected = viewModel::selectRoadmapFilter,
                                onStageClicked = viewModel::openStageDetail,
                                onDismissStageDetail = viewModel::dismissStageDetail
                            )

                            StudioTab.BRIDGE -> BridgeScreen(
                                uiState = uiState,
                                onCheckVersion = viewModel::checkBridgeVersion,
                                onShowMessage = { message ->
                                    scope.launch { snackbarHostState.showSnackbar(message) }
                                }
                            )
                        }
                    }
                }
            }
        }
    }
}
