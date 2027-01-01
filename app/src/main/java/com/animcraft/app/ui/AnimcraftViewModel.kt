package com.animcraft.app.ui

import androidx.lifecycle.ViewModel
import com.animcraft.app.NativeBridge
import com.animcraft.app.core.AnimcraftSelfTestRunner
import com.animcraft.app.core.CoreSelfTestResult
import com.animcraft.app.core.ProjectInfo
import com.animcraft.app.core.ProjectValidationResult
import com.animcraft.app.data.AnimcraftCatalog
import com.animcraft.app.data.RoadmapStage
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

enum class StudioTab {
    HOME,
    EDITOR,
    SETTINGS,
    ROADMAP,
    BRIDGE
}

enum class RoadmapFilter {
    ALL,
    ACTIVE,
    PLANNED
}

sealed interface FormValidationState {
    data class Valid(val info: ProjectInfo) : FormValidationState
    data class Error(val message: String) : FormValidationState
}

data class AnimcraftUiState(
    val selectedTab: StudioTab = StudioTab.HOME,
    val nameInput: String = ProjectInfo.SAMPLE.name,
    val fpsInput: String = ProjectInfo.SAMPLE.framesPerSecond.toString(),
    val widthInput: String = ProjectInfo.SAMPLE.width.toString(),
    val heightInput: String = ProjectInfo.SAMPLE.height.toString(),
    val validationState: FormValidationState = FormValidationState.Valid(ProjectInfo.SAMPLE),
    val selfTestResults: List<CoreSelfTestResult> = emptyList(),
    val roadmapFilter: RoadmapFilter = RoadmapFilter.ALL,
    val selectedStage: RoadmapStage? = null,
    val lastBridgeCheck: NativeBridge.VersionCheckResult
) {
    val filteredStages: List<RoadmapStage>
        get() = when (roadmapFilter) {
            RoadmapFilter.ALL -> AnimcraftCatalog.roadmapStages
            RoadmapFilter.ACTIVE -> AnimcraftCatalog.roadmapStages.filter { it.isActive }
            RoadmapFilter.PLANNED -> AnimcraftCatalog.roadmapStages.filter { !it.isActive }
        }

    val isNativeLoaded: Boolean
        get() = lastBridgeCheck.isLibraryLoaded

    val isJniCallSucceeded: Boolean
        get() = lastBridgeCheck.isCallSucceeded
}

class AnimcraftViewModel(
    private val bridge: NativeBridge = NativeBridge()
) : ViewModel() {

    private val _uiState = MutableStateFlow(
        AnimcraftUiState(
            lastBridgeCheck = bridge.projectFormatVersion()
        )
    )
    val uiState: StateFlow<AnimcraftUiState> = _uiState.asStateFlow()

    fun selectTab(tab: StudioTab) {
        _uiState.update { it.copy(selectedTab = tab) }
    }

    fun onNameChanged(value: String) {
        _uiState.update { it.copy(nameInput = value) }
    }

    fun onFpsChanged(value: String) {
        _uiState.update { it.copy(fpsInput = value.filter { ch -> ch.isDigit() || ch == '-' }) }
    }

    fun onWidthChanged(value: String) {
        _uiState.update { it.copy(widthInput = value.filter { ch -> ch.isDigit() || ch == '-' }) }
    }

    fun onHeightChanged(value: String) {
        _uiState.update { it.copy(heightInput = value.filter { ch -> ch.isDigit() || ch == '-' }) }
    }

    fun applyCanvasPreset(width: Int, height: Int, fps: Int? = null) {
        _uiState.update { state ->
            state.copy(
                widthInput = width.toString(),
                heightInput = height.toString(),
                fpsInput = fps?.toString() ?: state.fpsInput
            )
        }
        validateProjectMetadata()
    }

    fun resetToSample() {
        _uiState.update {
            it.copy(
                nameInput = ProjectInfo.SAMPLE.name,
                fpsInput = ProjectInfo.SAMPLE.framesPerSecond.toString(),
                widthInput = ProjectInfo.SAMPLE.width.toString(),
                heightInput = ProjectInfo.SAMPLE.height.toString(),
                validationState = FormValidationState.Valid(ProjectInfo.SAMPLE)
            )
        }
    }

    fun validateProjectMetadata(): Boolean {
        val current = _uiState.value
        val fps = current.fpsInput.toIntOrNull()
        val width = current.widthInput.toIntOrNull()
        val height = current.heightInput.toIntOrNull()

        if (fps == null || width == null || height == null) {
            _uiState.update {
                it.copy(
                    validationState = FormValidationState.Error(
                        "Masukkan angka bulat non-negatif yang valid"
                    )
                )
            }
            return false
        }

        val outcome = when (val result = ProjectInfo.create(current.nameInput, fps, width, height)) {
            is ProjectValidationResult.Valid -> FormValidationState.Valid(result.info)
            is ProjectValidationResult.Invalid -> FormValidationState.Error(result.error.message)
        }

        _uiState.update { it.copy(validationState = outcome) }
        return outcome is FormValidationState.Valid
    }

    fun runCoreSelfTests() {
        val results = AnimcraftSelfTestRunner.runAll(bridge)
        _uiState.update { it.copy(selfTestResults = results) }
    }

    fun selectRoadmapFilter(filter: RoadmapFilter) {
        _uiState.update { it.copy(roadmapFilter = filter) }
    }

    fun openStageDetail(stage: RoadmapStage) {
        _uiState.update { it.copy(selectedStage = stage) }
    }

    fun dismissStageDetail() {
        _uiState.update { it.copy(selectedStage = null) }
    }

    fun checkBridgeVersion() {
        _uiState.update { it.copy(lastBridgeCheck = bridge.projectFormatVersion()) }
    }
}
