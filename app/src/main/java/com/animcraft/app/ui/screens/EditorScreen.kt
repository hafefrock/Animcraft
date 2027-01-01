package com.animcraft.app.ui.screens

import android.graphics.PixelFormat
import android.view.SurfaceView
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.Brush
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.KeyboardArrowUp
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.filled.Layers
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.PanTool
import androidx.compose.material.icons.filled.Redo
import androidx.compose.material.icons.filled.Undo
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.TextButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableStateListOf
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
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.StrokeCap
import androidx.compose.ui.graphics.drawscope.StrokeJoin
import androidx.compose.ui.input.pointer.awaitEachGesture
import androidx.compose.ui.input.pointer.awaitFirstDown
import androidx.compose.ui.input.pointer.awaitPointerEvent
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
import com.animcraft.app.render.AndroidGlesSurfaceHost

private const val DOCUMENT_SIZE = 2048f

private data class EditorColor(val label: String, val red: Int, val green: Int, val blue: Int) {
    val preview: Color get() = Color(red, green, blue)
}

private val EDITOR_COLORS = listOf(
    EditorColor("Hitam", 25, 27, 32), EditorColor("Putih", 255, 255, 255),
    EditorColor("Merah", 225, 65, 75), EditorColor("Oranye", 245, 145, 55),
    EditorColor("Kuning", 245, 205, 65), EditorColor("Hijau", 65, 175, 115),
    EditorColor("Biru", 35, 105, 235), EditorColor("Ungu", 145, 95, 210)
)

private enum class EditorTool(val label: String) {
    BRUSH("Kuas"), ERASER("Penghapus"), HAND("Geser")
}

private data class EditorLayerState(
    val id: Long,
    val name: String,
    val visible: Boolean = true,
    val opacity: Int = 255
)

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
    var zoom by remember { mutableFloatStateOf(1f) }
    var panX by remember { mutableFloatStateOf(0f) }
    var panY by remember { mutableFloatStateOf(0f) }
    var renameLayerId by remember { mutableStateOf(0L) }
    var renameValue by remember { mutableStateOf("") }
    val latestDocumentHandle by rememberUpdatedState(documentHandle)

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
        message = "Kanvas 2048 × 2048 siap digambar"
    }

    Column(
        modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            IconButton(onClick = onBack) {
                Icon(Icons.Filled.ArrowBack, contentDescription = "Kembali")
            }
            Column(modifier = Modifier.weight(1f)) {
                Text("Animcraft", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
                Text("Proyek tanpa judul", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            IconButton(
                onClick = {
                    if (documentHandle > 0L && bridge.nativeRasterUndo(documentHandle)) {
                        host.requestRasterRender(documentHandle)
                        message = "Undo"
                    } else message = "Tidak ada langkah untuk Undo"
                },
                enabled = documentHandle > 0L,
                modifier = Modifier.testTag("editor_undo")
            ) { Icon(Icons.Filled.Undo, contentDescription = "Undo") }
            IconButton(
                onClick = {
                    if (documentHandle > 0L && bridge.nativeRasterRedo(documentHandle)) {
                        host.requestRasterRender(documentHandle)
                        message = "Redo"
                    } else message = "Tidak ada langkah untuk Redo"
                },
                enabled = documentHandle > 0L,
                modifier = Modifier.testTag("editor_redo")
            ) { Icon(Icons.Filled.Redo, contentDescription = "Redo") }
        }

        androidx.compose.material3.HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

        Row(modifier = Modifier.weight(1f).fillMaxWidth()) {
            Column(
                modifier = Modifier.padding(start = 6.dp, top = 8.dp, end = 6.dp),
                verticalArrangement = Arrangement.spacedBy(7.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                EditorTool.values().forEach { tool ->
                    val icon = when (tool) {
                        EditorTool.BRUSH -> Icons.Filled.Brush
                        EditorTool.ERASER -> Icons.Filled.Delete
                        EditorTool.HAND -> Icons.Filled.PanTool
                    }
                    Surface(
                        onClick = { selectedTool = tool },
                        shape = RoundedCornerShape(12.dp),
                        color = if (selectedTool == tool) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surfaceContainer,
                        modifier = Modifier.testTag("editor_tool_${tool.name.lowercase()}")
                    ) {
                        Column(
                            modifier = Modifier.size(width = 62.dp, height = 56.dp).padding(4.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.Center
                        ) {
                            Icon(icon, contentDescription = tool.label, tint = if (selectedTool == tool) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurfaceVariant)
                            Text(tool.label, style = MaterialTheme.typography.labelSmall, maxLines = 1)
                        }
                    }
                }
            }

            Column(modifier = Modifier.weight(1f).fillMaxSize().padding(end = 8.dp, top = 8.dp, bottom = 8.dp)) {
                Box(
                    modifier = Modifier.fillMaxWidth().weight(1f)
                        .clip(RoundedCornerShape(14.dp))
                        .background(MaterialTheme.colorScheme.surfaceContainerLow)
                        .border(1.dp, MaterialTheme.colorScheme.outlineVariant, RoundedCornerShape(14.dp)),
                    contentAlignment = Alignment.Center
                ) {
                    BoxWithConstraints(
                        modifier = Modifier.fillMaxSize(),
                        contentAlignment = Alignment.Center
                    ) {
                        val canvasSize = minOf(maxWidth, maxHeight)
                        Box(
                            modifier = Modifier.size(canvasSize)
                                .graphicsLayer {
                                    scaleX = zoom
                                    scaleY = zoom
                                    translationX = panX
                                    translationY = panY
                                }
                                .testTag("editor_canvas_viewport")
                                .then(
                                    if (selectedTool == EditorTool.HAND) {
                                        Modifier.pointerInput(selectedTool) {
                                            detectTransformGestures { centroid, pan, gestureZoom, _ ->
                                                val oldZoom = zoom
                                                val newZoom = (oldZoom * gestureZoom).coerceIn(0.25f, 5f)
                                                val appliedScale = newZoom / oldZoom
                                                val centerX = size.width / 2f
                                                val centerY = size.height / 2f
                                                val focalX = centroid.x - centerX
                                                val focalY = centroid.y - centerY
                                                panX = focalX - (focalX - panX) * appliedScale + pan.x
                                                panY = focalY - (focalY - panY) * appliedScale + pan.y
                                                zoom = newZoom
                                            }
                                        }
                                    } else Modifier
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
                                modifier = Modifier.fillMaxSize().testTag("editor_gles_surface")
                            )
                            if (documentHandle > 0L && (selectedTool == EditorTool.BRUSH || selectedTool == EditorTool.ERASER)) {
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .drawBehind {
                                            if (selectedTool == EditorTool.BRUSH && previewPoints.isNotEmpty()) {
                                                val previewWidth = (brushDiameter * size.width / DOCUMENT_SIZE).coerceAtLeast(1f)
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
                                                        style = Stroke(width = previewWidth, cap = StrokeCap.Round, join = StrokeJoin.Round)
                                                    )
                                                }
                                            }
                                        }
                                        .pointerInput(documentHandle, activeLayerId, selectedTool, selectedColor, brushDiameter) {
                                            val gesturePoints = mutableListOf<Float>()
                                            fun appendCanvasPoint(x: Float, y: Float) {
                                                val localX = x.coerceIn(0f, size.width.toFloat())
                                                val localY = y.coerceIn(0f, size.height.toFloat())
                                                gesturePoints.add((localX / size.width * DOCUMENT_SIZE).coerceIn(0f, DOCUMENT_SIZE - 1f))
                                                gesturePoints.add((localY / size.height * DOCUMENT_SIZE).coerceIn(0f, DOCUMENT_SIZE - 1f))
                                                previewPoints.add(Offset(localX, localY))
                                            }
                                            fun clearPreview() {
                                                previewPoints.clear()
                                                gesturePoints.clear()
                                            }
                                            fun commitGesture() {
                                                if (gesturePoints.isEmpty()) return
                                                val committed = bridge.nativeRasterDrawPolyline(
                                                    documentHandle, activeLayerId, brushDiameter,
                                                    selectedColor.red, selectedColor.green, selectedColor.blue,
                                                    255, gesturePoints.toFloatArray(),
                                                    selectedTool == EditorTool.ERASER
                                                )
                                                clearPreview()
                                                if (committed) {
                                                    host.requestRasterRender(documentHandle)
                                                    message = "Goresan tersimpan · Undo satu goresan"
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
                                                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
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
                Spacer(Modifier.height(6.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = if (rendererStatus.isPresenterReady) "GLES2 aktif · ${message}" else message,
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.weight(1f),
                        maxLines = 2
                    )
                    Text("${(zoom * 100).toInt()}%", style = MaterialTheme.typography.labelSmall)
                    OutlinedButton(
                        onClick = { zoom = (zoom / 1.25f).coerceAtLeast(0.25f) },
                        enabled = zoom > 0.25f,
                        modifier = Modifier.testTag("editor_zoom_out")
                    ) { Text("−") }
                    OutlinedButton(
                        onClick = { zoom = (zoom * 1.25f).coerceAtMost(5f) },
                        enabled = zoom < 5f,
                        modifier = Modifier.testTag("editor_zoom_in")
                    ) { Text("+") }
                    OutlinedButton(
                        onClick = { zoom = 1f; panX = 0f; panY = 0f },
                        modifier = Modifier.testTag("editor_fit_canvas")
                    ) { Text("Fit") }
                }
                if (selectedTool == EditorTool.BRUSH) {
                    Row(
                        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(7.dp)
                    ) {
                        Text("Warna", style = MaterialTheme.typography.labelSmall)
                        EDITOR_COLORS.forEach { color ->
                            Surface(
                                onClick = { selectedColor = color },
                                shape = RoundedCornerShape(50),
                                color = color.preview,
                                modifier = Modifier.size(28.dp).border(
                                    width = if (selectedColor == color) 3.dp else 1.dp,
                                    color = if (selectedColor == color) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outlineVariant,
                                    shape = RoundedCornerShape(50)
                                ).testTag("editor_color_" + color.label.lowercase())
                            ) {}
                        }
                        Text(selectedColor.label, style = MaterialTheme.typography.labelSmall)
                    }
                }
                if (selectedTool == EditorTool.BRUSH || selectedTool == EditorTool.ERASER) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(top = 2.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            if (selectedTool == EditorTool.BRUSH) "Ukuran kuas" else "Ukuran penghapus",
                            style = MaterialTheme.typography.labelSmall,
                            modifier = Modifier.width(94.dp)
                        )
                        Slider(
                            value = brushDiameter.toFloat(),
                            onValueChange = { brushDiameter = it.toInt().coerceIn(1, 128) },
                            valueRange = 1f..128f,
                            modifier = Modifier.weight(1f).testTag("editor_brush_size")
                        )
                        Text("$brushDiameter px", style = MaterialTheme.typography.labelSmall, modifier = Modifier.width(48.dp))
                    }
                }
            }
        }

        Surface(color = MaterialTheme.colorScheme.surfaceContainer, tonalElevation = 1.dp) {
            Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(7.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Filled.Layers, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(7.dp))
                    Text("Layer", style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
                    Text("${editorLayers.size} layer", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    OutlinedButton(
                        onClick = {
                            val newName = "Layer ${editorLayers.size + 1}"
                            val newId = bridge.nativeRasterAddLayer(documentHandle, newName)
                            if (newId > 0L) {
                                activeLayerId = newId
                                editorLayers.add(EditorLayerState(newId, newName))
                                host.requestRasterRender(documentHandle)
                                message = "Layer baru ditambahkan"
                            } else message = "Gagal menambah layer"
                        },
                        enabled = documentHandle > 0L,
                        modifier = Modifier.testTag("editor_add_layer")
                    ) { Text("+ Layer") }
                }
                Row(
                    modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    editorLayers.forEach { layer ->
                        Surface(
                            onClick = {
                                activeLayerId = layer.id
                                message = "${layer.name} aktif"
                            },
                            shape = RoundedCornerShape(10.dp),
                            color = if (activeLayerId == layer.id) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surface,
                            modifier = Modifier.testTag("editor_layer_${layer.id}")
                        ) {
                            Row(
                                modifier = Modifier.padding(start = 9.dp, end = 3.dp, top = 2.dp, bottom = 2.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Text(layer.name, style = MaterialTheme.typography.labelMedium)
                                IconButton(
                                    onClick = {
                                        val visible = !layer.visible
                                        if (bridge.nativeRasterSetLayerVisibility(documentHandle, layer.id, visible)) {
                                            val index = editorLayers.indexOfFirst { it.id == layer.id }
                                            if (index >= 0) editorLayers[index] = layer.copy(visible = visible)
                                            host.requestRasterRender(documentHandle)
                                            message = if (visible) "${layer.name} ditampilkan" else "${layer.name} disembunyikan"
                                        } else message = "Gagal mengubah visibilitas layer"
                                    },
                                    modifier = Modifier.size(34.dp).testTag("editor_layer_visibility_${layer.id}")
                                ) {
                                    Icon(
                                        if (layer.visible) Icons.Filled.Visibility else Icons.Filled.VisibilityOff,
                                        contentDescription = if (layer.visible) "Sembunyikan ${layer.name}" else "Tampilkan ${layer.name}",
                                        modifier = Modifier.size(18.dp)
                                    )
                                }
                            }
                        }
                    }
                }
                val selectedLayerIndex = editorLayers.indexOfFirst { it.id == activeLayerId }
                val selectedLayer = editorLayers.getOrNull(selectedLayerIndex)
                if (selectedLayer != null) {
                    Row(
                        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(2.dp)
                    ) {
                        Text("${selectedLayer.name}", style = MaterialTheme.typography.labelMedium, maxLines = 1)
                        IconButton(
                            onClick = { renameLayerId = selectedLayer.id; renameValue = selectedLayer.name },
                            modifier = Modifier.size(34.dp).testTag("editor_layer_rename")
                        ) { Icon(Icons.Filled.Edit, contentDescription = "Ubah nama layer", modifier = Modifier.size(18.dp)) }
                        IconButton(
                            onClick = {
                                if (editorLayers.size > 1 && bridge.nativeRasterRemoveLayer(documentHandle, selectedLayer.id)) {
                                    editorLayers.removeAt(selectedLayerIndex)
                                    val nextIndex = (selectedLayerIndex - 1).coerceAtLeast(0)
                                    activeLayerId = editorLayers[nextIndex].id
                                    host.requestRasterRender(documentHandle)
                                    message = "${selectedLayer.name} dihapus"
                                } else {
                                    message = "Minimal satu layer harus dipertahankan"
                                }
                            },
                            enabled = editorLayers.size > 1,
                            modifier = Modifier.size(34.dp).testTag("editor_layer_delete")
                        ) { Icon(Icons.Filled.Delete, contentDescription = "Hapus layer", modifier = Modifier.size(18.dp)) }
                        OutlinedButton(
                            onClick = {
                                val target = selectedLayerIndex + 1
                                if (target < editorLayers.size && bridge.nativeRasterMoveLayer(documentHandle, selectedLayer.id, target)) {
                                    editorLayers.removeAt(selectedLayerIndex)
                                    editorLayers.add(target, selectedLayer)
                                    message = "${selectedLayer.name} dipindah ke atas"
                                } else message = "Layer sudah paling atas atau gagal dipindah"
                            },
                            enabled = selectedLayerIndex < editorLayers.lastIndex,
                            modifier = Modifier.testTag("editor_layer_move_up")
                        ) { Icon(Icons.Filled.KeyboardArrowUp, contentDescription = "Naik") }
                        OutlinedButton(
                            onClick = {
                                val target = selectedLayerIndex - 1
                                if (target >= 0 && bridge.nativeRasterMoveLayer(documentHandle, selectedLayer.id, target)) {
                                    editorLayers.removeAt(selectedLayerIndex)
                                    editorLayers.add(target, selectedLayer)
                                    message = "${selectedLayer.name} dipindah ke bawah"
                                } else message = "Layer sudah paling bawah atau gagal dipindah"
                            },
                            enabled = selectedLayerIndex > 0,
                            modifier = Modifier.testTag("editor_layer_move_down")
                        ) { Icon(Icons.Filled.KeyboardArrowDown, contentDescription = "Turun") }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("Opacity", style = MaterialTheme.typography.labelSmall, modifier = Modifier.width(54.dp))
                        Slider(
                            value = selectedLayer.opacity / 255f,
                            onValueChange = { value ->
                                val opacity = (value * 255).toInt().coerceIn(0, 255)
                                if (bridge.nativeRasterSetLayerOpacity(documentHandle, selectedLayer.id, opacity)) {
                                    val index = editorLayers.indexOfFirst { it.id == selectedLayer.id }
                                    if (index >= 0) editorLayers[index] = selectedLayer.copy(opacity = opacity)
                                    host.requestRasterRender(documentHandle)
                                }
                            },
                            modifier = Modifier.weight(1f).testTag("editor_layer_opacity")
                        )
                        Text("${(selectedLayer.opacity / 255f * 100).toInt()}%", style = MaterialTheme.typography.labelSmall, modifier = Modifier.width(38.dp))
                    }
                }
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Filled.Movie, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(7.dp))
                    Text("Timeline", style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
                    Text("Animasi · tahap berikutnya", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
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
                            val name = renameValue.trim()
                            if (name.isNotEmpty() && bridge.nativeRasterRenameLayer(documentHandle, renameLayerId, name)) {
                                val index = editorLayers.indexOfFirst { it.id == renameLayerId }
                                if (index >= 0) editorLayers[index] = editorLayers[index].copy(name = name)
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
