package com.animcraft.app.ui.screens

import androidx.compose.ui.graphics.Color

internal const val DOCUMENT_SIZE: Float = 2048f
internal const val MIN_EDITOR_ZOOM: Float = 0.25f
internal const val MAX_EDITOR_ZOOM: Float = 5f
internal const val ZOOM_STEP_FACTOR: Float = 1.25f

internal data class EditorColor(
    val label: String,
    val red: Int,
    val green: Int,
    val blue: Int
) {
    val preview: Color get() = Color(red, green, blue)
}

internal val EDITOR_COLORS: List<EditorColor> = listOf(
    EditorColor("Hitam", 25, 27, 32),
    EditorColor("Putih", 255, 255, 255),
    EditorColor("Merah", 225, 65, 75),
    EditorColor("Oranye", 245, 145, 55),
    EditorColor("Kuning", 245, 205, 65),
    EditorColor("Hijau", 65, 175, 115),
    EditorColor("Biru", 35, 105, 235),
    EditorColor("Ungu", 145, 95, 210)
)

internal enum class EditorTool(val label: String) {
    BRUSH("Kuas"),
    ERASER("Penghapus"),
    HAND("Geser")
}

internal data class EditorLayerState(
    val id: Long,
    val name: String,
    val visible: Boolean = true,
    val opacity: Int = 255
)

internal data class EditorViewportState(
    val zoom: Float = 1f,
    val panX: Float = 0f,
    val panY: Float = 0f
) {
    fun zoomOut(): EditorViewportState =
        copy(zoom = (zoom / ZOOM_STEP_FACTOR).coerceAtLeast(MIN_EDITOR_ZOOM))

    fun zoomIn(): EditorViewportState =
        copy(zoom = (zoom * ZOOM_STEP_FACTOR).coerceAtMost(MAX_EDITOR_ZOOM))

    fun fit(): EditorViewportState = EditorViewportState()

    fun applyTransform(
        centroidX: Float,
        centroidY: Float,
        panDeltaX: Float,
        panDeltaY: Float,
        gestureZoom: Float,
        viewportWidth: Float,
        viewportHeight: Float
    ): EditorViewportState {
        val oldZoom = zoom.coerceIn(MIN_EDITOR_ZOOM, MAX_EDITOR_ZOOM)
        val safeGestureZoom = if (gestureZoom.isFinite() && gestureZoom > 0f) gestureZoom else 1f
        val newZoom = (oldZoom * safeGestureZoom).coerceIn(MIN_EDITOR_ZOOM, MAX_EDITOR_ZOOM)
        val appliedScale = newZoom / oldZoom
        val centerX = viewportWidth / 2f
        val centerY = viewportHeight / 2f
        val focalX = centroidX - centerX
        val focalY = centroidY - centerY
        return EditorViewportState(
            zoom = newZoom,
            panX = focalX - (focalX - panX) * appliedScale + panDeltaX,
            panY = focalY - (focalY - panY) * appliedScale + panDeltaY
        )
    }
}

internal data class DocumentPoint(val x: Float, val y: Float)

internal fun mapTouchToDocument(
    localX: Float,
    localY: Float,
    canvasWidth: Float,
    canvasHeight: Float,
    documentSize: Float = DOCUMENT_SIZE
): DocumentPoint? {
    if (canvasWidth <= 0f || canvasHeight <= 0f || documentSize <= 1f) return null
    val clampedX = localX.coerceIn(0f, canvasWidth)
    val clampedY = localY.coerceIn(0f, canvasHeight)
    val maxCoord = documentSize - 1f
    return DocumentPoint(
        x = (clampedX / canvasWidth * documentSize).coerceIn(0f, maxCoord),
        y = (clampedY / canvasHeight * documentSize).coerceIn(0f, maxCoord)
    )
}

internal object EditorLayerOps {

    fun nextLayerName(existingLayers: List<EditorLayerState>): String {
        val existingNames = existingLayers.map { it.name }.toSet()
        var index = existingLayers.size + 1
        while ("Layer $index" in existingNames) {
            index += 1
        }
        return "Layer $index"
    }

    fun moveUp(
        layers: List<EditorLayerState>,
        layerId: Long
    ): Pair<List<EditorLayerState>, Int>? {
        val currentIndex = layers.indexOfFirst { it.id == layerId }
        if (currentIndex < 0 || currentIndex >= layers.lastIndex) return null
        val targetIndex = currentIndex + 1
        val updated = layers.toMutableList()
        val moved = updated.removeAt(currentIndex)
        updated.add(targetIndex, moved)
        return updated to targetIndex
    }

    fun moveDown(
        layers: List<EditorLayerState>,
        layerId: Long
    ): Pair<List<EditorLayerState>, Int>? {
        val currentIndex = layers.indexOfFirst { it.id == layerId }
        if (currentIndex <= 0) return null
        val targetIndex = currentIndex - 1
        val updated = layers.toMutableList()
        val moved = updated.removeAt(currentIndex)
        updated.add(targetIndex, moved)
        return updated to targetIndex
    }

    fun removeById(
        layers: List<EditorLayerState>,
        layerId: Long
    ): Pair<List<EditorLayerState>, Long>? {
        if (layers.size <= 1) return null
        val index = layers.indexOfFirst { it.id == layerId }
        if (index < 0) return null
        val updated = layers.toMutableList()
        updated.removeAt(index)
        val nextActiveIndex = (index - 1).coerceAtLeast(0)
        return updated to updated[nextActiveIndex].id
    }

    fun setVisibility(
        layers: List<EditorLayerState>,
        layerId: Long,
        visible: Boolean
    ): List<EditorLayerState> = layers.map { layer ->
        if (layer.id == layerId) layer.copy(visible = visible) else layer
    }

    fun setOpacity(
        layers: List<EditorLayerState>,
        layerId: Long,
        opacity: Int
    ): List<EditorLayerState> {
        val clamped = opacity.coerceIn(0, 255)
        return layers.map { layer ->
            if (layer.id == layerId) layer.copy(opacity = clamped) else layer
        }
    }

    fun rename(
        layers: List<EditorLayerState>,
        layerId: Long,
        rawName: String
    ): Pair<List<EditorLayerState>, String>? {
        val trimmed = rawName.trim().take(48)
        if (trimmed.isEmpty()) return null
        if (layers.none { it.id == layerId }) return null
        return layers.map { layer ->
            if (layer.id == layerId) layer.copy(name = trimmed) else layer
        } to trimmed
    }
}
