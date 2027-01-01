package com.animcraft.app.ui.screens

import android.graphics.PixelFormat
import android.view.SurfaceView
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Layers
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.ZoomIn
import androidx.compose.material.icons.filled.ZoomOut
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.VerticalDivider
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.animcraft.app.NativeBridge
import com.animcraft.app.core.TimelineController
import com.animcraft.app.render.AndroidGlesSurfaceHost
import com.animcraft.app.ui.components.EditorBottomDock
import com.animcraft.app.ui.components.EditorColorPaletteRow
import com.animcraft.app.ui.components.EditorLayerPanelContent
import com.animcraft.app.ui.components.EditorTimelineSheetContent
import com.animcraft.app.ui.components.EditorToolIcon
import com.animcraft.app.ui.components.EditorTopBar
import com.animcraft.app.ui.components.studioCheckerboard
import kotlinx.coroutines.delay

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EditorScreen(onBack: () -> Unit) {
    val lifecycleOwner = LocalLifecycleOwner.current
    val bridge = remember { NativeBridge() }
    val host = remember { AndroidGlesSurfaceHost(bridge) }
    val rendererStatus by host.status.collectAsStateWithLifecycle()
    var surfaceViewRef by remember { mutableStateOf<SurfaceView?>(null) }
    var documentHandle by remember { mutableStateOf(0L) }
    var activeLayerId by remember { mutableStateOf(0L) }
    val editorLayers = remember { mutableStateListOf<EditorLayerState>() }
    val previewPoints = remember(documentHandle) { mutableStateListOf<Offset>() }
    var selectedTool by remember { mutableStateOf(EditorTool.BRUSH) }
    var brushDiameter by remember { mutableStateOf(12) }
    var selectedColor by remember { mutableStateOf(EDITOR_COLORS[6]) }
    var message by remember { mutableStateOf("Menyiapkan kanvas…") }
    var viewport by remember { mutableStateOf(EditorViewportState()) }
    var renameLayerId by remember { mutableStateOf(0L) }
    var renameValue by remember { mutableStateOf("") }
    var isColorTrayOpen by remember { mutableStateOf(false) }
    var isLayerSheetOpen by remember { mutableStateOf(false) }
    var isSideLayerPanelOpen by remember { mutableStateOf(true) }
    var isTimelineOpen by remember { mutableStateOf(false) }
    var timelineState by remember { mutableStateOf(TimelineController.defaultState()) }
    val latestDocumentHandle by rememberUpdatedState(documentHandle)

    LaunchedEffect(
        isTimelineOpen,
        timelineState.isPlaying,
        timelineState.fpsPreset,
        timelineState.loopMode,
        timelineState.totalFrames
    ) {
        while (isTimelineOpen && timelineState.isPlaying) {
            delay(timelineState.fpsPreset.frameDurationMs)
            timelineState = TimelineController.stepNext(timelineState)
        }
    }

    DisposableEffect(lifecycleOwner, host) {
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_PAUSE -> host.onPause()
                Lifecycle.Event.ON_RESUME -> host.onResume()
                else -> Unit
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose {
            lifecycleOwner.lifecycle.removeObserver(observer)
            surfaceViewRef?.holder?.removeCallback(host.surfaceCallback)
            surfaceViewRef = null
            host.release()
            if (latestDocumentHandle > 0L) {
                runCatching { bridge.nativeDestroyRasterDocument(latestDocumentHandle) }
            }
        }
    }

    LaunchedEffect(Unit) {
        val load = bridge.ensureLibraryLoaded()
        if (!load.isLoaded) {
            message = load.diagnosticMessage ?: "Library renderer tidak tersedia"
            return@LaunchedEffect
        }
        val handle = runCatching { bridge.nativeCreateRasterDocument(2048, 2048, 128) }
            .getOrDefault(0L)
        if (handle <= 0L) {
            message = "Dokumen kanvas gagal dibuat"
            return@LaunchedEffect
        }
        val layer = runCatching { bridge.nativeRasterAddLayer(handle, "Layer 1") }
            .getOrDefault(0L)
        if (layer <= 0L) {
            bridge.nativeDestroyRasterDocument(handle)
            message = "Layer awal gagal dibuat"
            return@LaunchedEffect
        }
        documentHandle = handle
        activeLayerId = layer
        editorLayers.clear()
        editorLayers.add(EditorLayerState(layer, "Layer 1"))
        host.requestRasterRender(handle)
        message = "2048 × 2048 siap"
    }

    val onAddLayer = {
        val newName = EditorLayerOps.nextLayerName(editorLayers)
        val newId = bridge.nativeRasterAddLayer(documentHandle, newName)
        if (newId > 0L) {
            activeLayerId = newId
            editorLayers.add(EditorLayerState(newId, newName))
            host.requestRasterRender(documentHandle)
            message = "$newName ditambahkan"
        } else {
            message = "Gagal menambah layer"
        }
    }
    val onSelectLayer: (EditorLayerState) -> Unit = { layer ->
        activeLayerId = layer.id
        message = "${layer.name} aktif"
    }
    val onToggleVisibility: (EditorLayerState) -> Unit = { layer ->
        val visible = !layer.visible
        if (bridge.nativeRasterSetLayerVisibility(documentHandle, layer.id, visible)) {
            val updated = EditorLayerOps.setVisibility(editorLayers, layer.id, visible)
            editorLayers.clear()
            editorLayers.addAll(updated)
            host.requestRasterRender(documentHandle)
            message = if (visible) "${layer.name} ditampilkan" else "${layer.name} disembunyikan"
        } else {
            message = "Gagal mengubah visibilitas layer"
        }
    }
    val onDeleteLayer: (EditorLayerState) -> Unit = { layer ->
        val removal = EditorLayerOps.removeById(editorLayers, layer.id)
        if (removal != null && bridge.nativeRasterRemoveLayer(documentHandle, layer.id)) {
            editorLayers.clear()
            editorLayers.addAll(removal.first)
            activeLayerId = removal.second
            host.requestRasterRender(documentHandle)
            message = "${layer.name} dihapus"
        } else {
            message = "Minimal satu layer harus dipertahankan"
        }
    }
    val onMoveUp: (EditorLayerState) -> Unit = { layer ->
        val moved = EditorLayerOps.moveUp(editorLayers, layer.id)
        if (moved != null && bridge.nativeRasterMoveLayer(documentHandle, layer.id, moved.second)) {
            editorLayers.clear()
            editorLayers.addAll(moved.first)
            host.requestRasterRender(documentHandle)
            message = "${layer.name} dipindah ke atas"
        } else {
            message = "Layer sudah paling atas"
        }
    }
    val onMoveDown: (EditorLayerState) -> Unit = { layer ->
        val moved = EditorLayerOps.moveDown(editorLayers, layer.id)
        if (moved != null && bridge.nativeRasterMoveLayer(documentHandle, layer.id, moved.second)) {
            editorLayers.clear()
            editorLayers.addAll(moved.first)
            host.requestRasterRender(documentHandle)
            message = "${layer.name} dipindah ke bawah"
        } else {
            message = "Layer sudah paling bawah"
        }
    }
    val onOpacityChange: (EditorLayerState, Int) -> Unit = { layer, opacity ->
        if (bridge.nativeRasterSetLayerOpacity(documentHandle, layer.id, opacity)) {
            val updated = EditorLayerOps.setOpacity(editorLayers, layer.id, opacity)
            editorLayers.clear()
            editorLayers.addAll(updated)
            host.requestRasterRender(documentHandle)
        }
    }

    val statusSubtitle = if (rendererStatus.isPresenterReady) "GLES2 · $message" else message

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
    ) {
        EditorTopBar(
            title = "Animcraft",
            subtitle = statusSubtitle,
            isRendererReady = rendererStatus.isPresenterReady,
            canUndoRedo = documentHandle > 0L,
            zoomPercent = (viewport.zoom * 100).toInt(),
            onBack = onBack,
            onUndo = {
                if (documentHandle > 0L && bridge.nativeRasterUndo(documentHandle)) {
                    host.requestRasterRender(documentHandle)
                    message = "Undo"
                } else {
                    message = "Tidak ada langkah Undo"
                }
            },
            onRedo = {
                if (documentHandle > 0L && bridge.nativeRasterRedo(documentHandle)) {
                    host.requestRasterRender(documentHandle)
                    message = "Redo"
                } else {
                    message = "Tidak ada langkah Redo"
                }
            },
            onFit = { viewport = viewport.fit() }
        )

        BoxWithConstraints(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
        ) {
            val isWideLayout = maxWidth >= 600.dp

            val canvasStage: @Composable (Modifier) -> Unit = { stageModifier ->
                Box(
                    modifier = stageModifier
                        .background(MaterialTheme.colorScheme.surfaceContainerLowest)
                        .padding(10.dp),
                    contentAlignment = Alignment.Center
                ) {
                    BoxWithConstraints(
                        modifier = Modifier.fillMaxSize(),
                        contentAlignment = Alignment.Center
                    ) {
                        val canvasSize = minOf(maxWidth, maxHeight)
                        Box(
                            modifier = Modifier
                                .size(canvasSize)
                                .graphicsLayer {
                                    scaleX = viewport.zoom
                                    scaleY = viewport.zoom
                                    translationX = viewport.panX
                                    translationY = viewport.panY
                                }
                                .clip(RoundedCornerShape(4.dp))
                                .studioCheckerboard(
                                    tileSize = 14.dp,
                                    lightColor = MaterialTheme.colorScheme.surfaceContainerHigh,
                                    darkColor = MaterialTheme.colorScheme.surfaceContainer
                                )
                                .border(
                                    width = 1.dp,
                                    color = MaterialTheme.colorScheme.outline,
                                    shape = RoundedCornerShape(4.dp)
                                )
                                .testTag("editor_canvas_viewport")
                                .then(
                                    if (selectedTool == EditorTool.HAND) {
                                        Modifier.pointerInput(selectedTool) {
                                            detectTransformGestures { centroid, pan, gestureZoom, _ ->
                                                viewport = viewport.applyTransform(
                                                    centroidX = centroid.x,
                                                    centroidY = centroid.y,
                                                    panDeltaX = pan.x,
                                                    panDeltaY = pan.y,
                                                    gestureZoom = gestureZoom,
                                                    viewportWidth = size.width.toFloat(),
                                                    viewportHeight = size.height.toFloat()
                                                )
                                            }
                                        }
                                    } else {
                                        Modifier
                                    }
                                ),
                            contentAlignment = Alignment.Center
                        ) {
                            AndroidView(
                                factory = { context ->
                                    SurfaceView(context).apply {
                                        holder.setFormat(PixelFormat.RGBA_8888)
                                        holder.addCallback(host.surfaceCallback)
                                        surfaceViewRef = this
                                    }
                                },
                                onRelease = { view ->
                                    view.holder.removeCallback(host.surfaceCallback)
                                    if (surfaceViewRef === view) surfaceViewRef = null
                                },
                                modifier = Modifier
                                    .fillMaxSize()
                                    .testTag("editor_gles_surface")
                            )
                            if (documentHandle > 0L && (selectedTool == EditorTool.BRUSH || selectedTool == EditorTool.ERASER)) {
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .drawBehind {
                                            if (selectedTool == EditorTool.BRUSH && previewPoints.isNotEmpty()) {
                                                val previewWidth =
                                                    (brushDiameter * size.width / DOCUMENT_SIZE).coerceAtLeast(1f)
                                                if (previewPoints.size == 1) {
                                                    drawCircle(
                                                        color = selectedColor.preview,
                                                        radius = previewWidth / 2f,
                                                        center = previewPoints.first()
                                                    )
                                                } else {
                                                    val previewPath = Path().apply {
                                                        moveTo(previewPoints.first().x, previewPoints.first().y)
                                                        previewPoints.drop(1).forEach { lineTo(it.x, it.y) }
                                                    }
                                                    drawPath(
                                                        path = previewPath,
                                                        color = selectedColor.preview,
                                                        style = Stroke(
                                                            width = previewWidth,
                                                            cap = StrokeCap.Round,
                                                            join = StrokeJoin.Round
                                                        )
                                                    )
                                                }
                                            }
                                        }
                                        .pointerInput(
                                            documentHandle,
                                            activeLayerId,
                                            selectedTool,
                                            selectedColor,
                                            brushDiameter
                                        ) {
                                            val gesturePoints = mutableListOf<Float>()
                                            fun appendCanvasPoint(x: Float, y: Float) {
                                                val docPoint = mapTouchToDocument(
                                                    localX = x,
                                                    localY = y,
                                                    canvasWidth = size.width.toFloat(),
                                                    canvasHeight = size.height.toFloat()
                                                ) ?: return
                                                val localX = x.coerceIn(0f, size.width.toFloat())
                                                val localY = y.coerceIn(0f, size.height.toFloat())
                                                gesturePoints.add(docPoint.x)
                                                gesturePoints.add(docPoint.y)
                                                previewPoints.add(Offset(localX, localY))
                                            }
                                            fun clearPreview() {
                                                previewPoints.clear()
                                                gesturePoints.clear()
                                            }
                                            fun commitGesture() {
                                                if (gesturePoints.isEmpty()) return
                                                val committed = bridge.nativeRasterDrawPolyline(
                                                    documentHandle,
                                                    activeLayerId,
                                                    brushDiameter,
                                                    selectedColor.red,
                                                    selectedColor.green,
                                                    selectedColor.blue,
                                                    255,
                                                    gesturePoints.toFloatArray(),
                                                    selectedTool == EditorTool.ERASER
                                                )
                                                clearPreview()
                                                if (committed) {
                                                    host.requestRasterRender(documentHandle)
                                                    message = "Goresan tersimpan"
                                                } else {
                                                    message = "Goresan gagal disimpan"
                                                }
                                            }
                                            awaitEachGesture {
                                                val down = awaitFirstDown(requireUnconsumed = false)
                                                clearPreview()
                                                appendCanvasPoint(down.position.x, down.position.y)
                                                var lastPosition = down.position
                                                var completed = false
                                                try {
                                                    while (true) {
                                                        val event = awaitPointerEvent()
                                                        val change = event.changes.firstOrNull { it.id == down.id }
                                                            ?: break
                                                        if (change.position != lastPosition) {
                                                            appendCanvasPoint(change.position.x, change.position.y)
                                                            lastPosition = change.position
                                                        }
                                                        change.consume()
                                                        if (!change.pressed) break
                                                    }
                                                    commitGesture()
                                                    completed = true
                                                } finally {
                                                    if (!completed) clearPreview()
                                                }
                                            }
                                        }
                                )
                            }
                        }
                    }
                }
            }

            if (isWideLayout) {
                Row(modifier = Modifier.fillMaxSize()) {
                    // Slim left tool rail for tablets / landscape phones.
                    Surface(
                        color = MaterialTheme.colorScheme.surfaceContainer,
                        modifier = Modifier
                            .fillMaxHeight()
                            .width(72.dp)
                    ) {
                        Column(
                            modifier = Modifier
                                .fillMaxSize()
                                .padding(vertical = 8.dp, horizontal = 6.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            EditorTool.entries.forEach { tool ->
                                val active = selectedTool == tool
                                Surface(
                                    onClick = { selectedTool = tool },
                                    shape = RoundedCornerShape(12.dp),
                                    color = if (active) {
                                        MaterialTheme.colorScheme.primaryContainer
                                    } else {
                                        Color.Transparent
                                    },
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .testTag("editor_tool_${tool.name.lowercase()}")
                                ) {
                                    Column(
                                        modifier = Modifier
                                            .heightIn(min = 52.dp)
                                            .padding(4.dp),
                                        horizontalAlignment = Alignment.CenterHorizontally,
                                        verticalArrangement = Arrangement.Center
                                    ) {
                                        Icon(
                                            imageVector = EditorToolIcon(tool),
                                            contentDescription = tool.label,
                                            tint = if (active) {
                                                MaterialTheme.colorScheme.onPrimaryContainer
                                            } else {
                                                MaterialTheme.colorScheme.onSurfaceVariant
                                            },
                                            modifier = Modifier.size(20.dp)
                                        )
                                        Text(
                                            text = tool.label,
                                            style = MaterialTheme.typography.labelSmall,
                                            maxLines = 1
                                        )
                                    }
                                }
                            }
                            Spacer(modifier = Modifier.weight(1f))
                            IconButton(
                                onClick = { viewport = viewport.zoomIn() },
                                enabled = viewport.zoom < MAX_EDITOR_ZOOM,
                                modifier = Modifier.testTag("editor_zoom_in")
                            ) {
                                Icon(Icons.Filled.ZoomIn, contentDescription = "Perbesar")
                            }
                            IconButton(
                                onClick = { viewport = viewport.zoomOut() },
                                enabled = viewport.zoom > MIN_EDITOR_ZOOM,
                                modifier = Modifier.testTag("editor_zoom_out")
                            ) {
                                Icon(Icons.Filled.ZoomOut, contentDescription = "Perkecil")
                            }
                            Surface(
                                onClick = { isSideLayerPanelOpen = !isSideLayerPanelOpen },
                                shape = RoundedCornerShape(12.dp),
                                color = if (isSideLayerPanelOpen) {
                                    MaterialTheme.colorScheme.primaryContainer
                                } else {
                                    Color.Transparent
                                },
                                modifier = Modifier.testTag("editor_layers_toggle")
                            ) {
                                Column(
                                    modifier = Modifier
                                        .heightIn(min = 48.dp)
                                        .padding(horizontal = 10.dp, vertical = 6.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally
                                ) {
                                    Icon(
                                        imageVector = Icons.Filled.Layers,
                                        contentDescription = "Panel layer",
                                        modifier = Modifier.size(20.dp)
                                    )
                                    Text(
                                        text = "${editorLayers.size}",
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                }
                            }
                            Surface(
                                onClick = { isTimelineOpen = true },
                                shape = RoundedCornerShape(12.dp),
                                color = if (isTimelineOpen) {
                                    MaterialTheme.colorScheme.primaryContainer
                                } else {
                                    Color.Transparent
                                },
                                modifier = Modifier.testTag("editor_timeline_rail_button")
                            ) {
                                Column(
                                    modifier = Modifier
                                        .heightIn(min = 48.dp)
                                        .padding(horizontal = 8.dp, vertical = 6.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally
                                ) {
                                    Icon(
                                        imageVector = Icons.Filled.Movie,
                                        contentDescription = "Buka timeline pratinjau",
                                        modifier = Modifier.size(20.dp)
                                    )
                                    Text(
                                        text = "${timelineState.currentFrame + 1}",
                                        style = MaterialTheme.typography.labelSmall,
                                        fontWeight = FontWeight.SemiBold
                                    )
                                }
                            }
                        }
                    }

                    VerticalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                    ) {
                        canvasStage(
                            Modifier
                                .weight(1f)
                                .fillMaxWidth()
                        )
                        AnimatedVisibility(
                            visible = selectedTool == EditorTool.BRUSH || selectedTool == EditorTool.ERASER
                        ) {
                            Surface(color = MaterialTheme.colorScheme.surfaceContainer) {
                                Column(modifier = Modifier.fillMaxWidth()) {
                                    if (selectedTool == EditorTool.BRUSH) {
                                        EditorColorPaletteRow(
                                            selectedColor = selectedColor,
                                            onSelectColor = { selectedColor = it }
                                        )
                                    }
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .padding(horizontal = 14.dp, vertical = 2.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                                    ) {
                                        Text(
                                            text = if (selectedTool == EditorTool.BRUSH) "Kuas" else "Penghapus",
                                            style = MaterialTheme.typography.labelSmall
                                        )
                                        Slider(
                                            value = brushDiameter.toFloat(),
                                            onValueChange = { brushDiameter = it.toInt().coerceIn(1, 128) },
                                            valueRange = 1f..128f,
                                            modifier = Modifier
                                                .weight(1f)
                                                .testTag("editor_brush_size")
                                        )
                                        Text(
                                            text = "$brushDiameter px",
                                            style = MaterialTheme.typography.labelSmall,
                                            modifier = Modifier.width(44.dp)
                                        )
                                    }
                                }
                            }
                        }
                    }

                    if (isSideLayerPanelOpen) {
                        VerticalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                        Surface(
                            color = MaterialTheme.colorScheme.surfaceContainer,
                            modifier = Modifier
                                .fillMaxHeight()
                                .width(276.dp)
                        ) {
                            EditorLayerPanelContent(
                                layers = editorLayers,
                                activeLayerId = activeLayerId,
                                isDocumentReady = documentHandle > 0L,
                                showCloseButton = true,
                                onClose = { isSideLayerPanelOpen = false },
                                onAddLayer = onAddLayer,
                                onSelectLayer = onSelectLayer,
                                onToggleVisibility = onToggleVisibility,
                                onRenameClick = { renameLayerId = it.id; renameValue = it.name },
                                onDeleteClick = onDeleteLayer,
                                onMoveUp = onMoveUp,
                                onMoveDown = onMoveDown,
                                onOpacityChange = onOpacityChange,
                                currentFrameNumber = timelineState.currentFrame + 1,
                                totalFrames = timelineState.totalFrames,
                                onOpenTimeline = { isTimelineOpen = true }
                            )
                        }
                    }
                }
            } else {
                // Portrait phone layout: maximal canvas center + ibisPaint-inspired bottom dock.
                Column(modifier = Modifier.fillMaxSize()) {
                    canvasStage(
                        Modifier
                            .weight(1f)
                            .fillMaxWidth()
                    )
                    EditorBottomDock(
                        selectedTool = selectedTool,
                        brushDiameter = brushDiameter,
                        selectedColor = selectedColor,
                        zoom = viewport.zoom,
                        layerCount = editorLayers.size,
                        isColorTrayOpen = isColorTrayOpen,
                        isLayerSheetOpen = isLayerSheetOpen,
                        onSelectTool = { tool ->
                            selectedTool = tool
                            if (tool == EditorTool.HAND) isColorTrayOpen = false
                        },
                        onBrushDiameterChange = { brushDiameter = it },
                        onSelectColor = { selectedColor = it },
                        onToggleColorTray = { isColorTrayOpen = !isColorTrayOpen },
                        onZoomOut = { viewport = viewport.zoomOut() },
                        onZoomIn = { viewport = viewport.zoomIn() },
                        onOpenLayers = { isLayerSheetOpen = true }
                    )
                }
            }
        }

        if (isLayerSheetOpen) {
            val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
            ModalBottomSheet(
                onDismissRequest = { isLayerSheetOpen = false },
                sheetState = sheetState,
                containerColor = MaterialTheme.colorScheme.surfaceContainer
            ) {
                EditorLayerPanelContent(
                    layers = editorLayers,
                    activeLayerId = activeLayerId,
                    isDocumentReady = documentHandle > 0L,
                    showCloseButton = false,
                    onClose = { isLayerSheetOpen = false },
                    onAddLayer = onAddLayer,
                    onSelectLayer = onSelectLayer,
                    onToggleVisibility = onToggleVisibility,
                    onRenameClick = { renameLayerId = it.id; renameValue = it.name },
                    onDeleteClick = onDeleteLayer,
                    onMoveUp = onMoveUp,
                    onMoveDown = onMoveDown,
                    onOpacityChange = onOpacityChange,
                    currentFrameNumber = timelineState.currentFrame + 1,
                    totalFrames = timelineState.totalFrames,
                    onOpenTimeline = {
                        isLayerSheetOpen = false
                        isTimelineOpen = true
                    }
                )
                Spacer(modifier = Modifier.height(12.dp))
            }
        }

        if (isTimelineOpen) {
            val timelineSheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
            ModalBottomSheet(
                onDismissRequest = {
                    isTimelineOpen = false
                    if (timelineState.isPlaying) {
                        timelineState = timelineState.copy(isPlaying = false)
                    }
                },
                sheetState = timelineSheetState,
                containerColor = MaterialTheme.colorScheme.surfaceContainer
            ) {
                EditorTimelineSheetContent(
                    state = timelineState,
                    onStateChange = { timelineState = it },
                    onStatusMessage = { message = it }
                )
            }
        }

        if (renameLayerId > 0L) {
            AlertDialog(
                onDismissRequest = { renameLayerId = 0L },
                title = { Text("Ubah nama layer") },
                text = {
                    OutlinedTextField(
                        value = renameValue,
                        onValueChange = { renameValue = it.take(48) },
                        singleLine = true,
                        label = { Text("Nama layer") }
                    )
                },
                confirmButton = {
                    TextButton(
                        onClick = {
                            val renamed = EditorLayerOps.rename(editorLayers, renameLayerId, renameValue)
                            if (renamed != null && bridge.nativeRasterRenameLayer(documentHandle, renameLayerId, renamed.second)) {
                                editorLayers.clear()
                                editorLayers.addAll(renamed.first)
                                message = "Nama layer diperbarui"
                            } else {
                                message = "Nama layer tidak valid atau gagal disimpan"
                            }
                            renameLayerId = 0L
                        }
                    ) { Text("Simpan") }
                },
                dismissButton = {
                    TextButton(onClick = { renameLayerId = 0L }) { Text("Batal") }
                }
            )
        }
    }
}
