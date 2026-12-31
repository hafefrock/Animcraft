package com.animcraft.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import com.animcraft.app.NativeBridge
import com.animcraft.app.render.AndroidGlesSurfaceHost

/**
 * Diagnostic-only controls for exercising the native raster document API.
 * The GLES call is always routed through the surface owner's render thread.
 */
@Composable
fun RasterDocumentTestControls(host: AndroidGlesSurfaceHost) {
    val bridge = remember { NativeBridge() }
    var documentHandle by remember { mutableStateOf(0L) }
    val latestDocumentHandle by rememberUpdatedState(documentHandle)
    var activeLayerId by remember { mutableStateOf(0L) }
    var upperLayerId by remember { mutableStateOf(0L) }
    var upperLayerVisible by remember { mutableStateOf(true) }
    var message by remember { mutableStateOf("Belum ada dokumen raster") }

    DisposableEffect(Unit) {
        onDispose {
            if (latestDocumentHandle > 0L) {
                runCatching { bridge.nativeDestroyRasterDocument(latestDocumentHandle) }
            }
        }
    }

    fun render() {
        if (documentHandle <= 0L) {
            message = "Buat dokumen raster terlebih dahulu"
            return
        }
        host.requestRasterRender(documentHandle)
        message = "Render raster dimasukkan ke antrean thread GLES2"
    }

    fun createSample() {
        val load = bridge.ensureLibraryLoaded()
        if (!load.isLoaded) {
            message = load.diagnosticMessage ?: "Library native tidak tersedia"
            return
        }
        if (documentHandle > 0L) {
            runCatching { bridge.nativeDestroyRasterDocument(documentHandle) }
        }
        val doc = runCatching { bridge.nativeCreateRasterDocument(512, 512, 64) }
            .getOrElse {
                message = "Gagal membuat dokumen: ${it.message ?: it::class.java.simpleName}"
                return
            }
        if (doc <= 0L) {
            message = "nativeCreateRasterDocument mengembalikan handle tidak valid"
            return
        }
        documentHandle = doc
        val baseLayer = runCatching { bridge.nativeRasterAddLayer(doc, "Sketsa") }.getOrDefault(0L)
        if (baseLayer <= 0L) {
            bridge.nativeDestroyRasterDocument(doc)
            documentHandle = 0L
            message = "Gagal membuat layer pertama"
            return
        }
        activeLayerId = baseLayer
        val topLayer = runCatching { bridge.nativeRasterAddLayer(doc, "Aksen") }.getOrDefault(0L)
        upperLayerId = topLayer
        upperLayerVisible = true
        val baseStroke = bridge.nativeRasterDrawStroke(
            doc, baseLayer, 26, 40, 130, 245, 255,
            70f, 90f, 430f, 410f, false
        )
        val accentStroke = topLayer > 0L && bridge.nativeRasterDrawStroke(
            doc, topLayer, 18, 255, 150, 35, 255,
            90f, 390f, 420f, 120f, false
        )
        render()
        message = if (baseStroke && accentStroke) {
            "Dokumen 512×512 dibuat; dua layer dan dua stroke berhasil"
        } else {
            "Dokumen dibuat, tetapi salah satu stroke contoh gagal"
        }
    }

    fun addBrushStroke() {
        if (documentHandle <= 0L || activeLayerId <= 0L) {
            message = "Buat dokumen raster terlebih dahulu"
            return
        }
        val ok = bridge.nativeRasterDrawStroke(
            documentHandle, activeLayerId, 32, 40, 190, 110, 255,
            80f, 250f, 430f, 250f, false
        )
        message = if (ok) "Stroke brush berhasil ditambahkan" else "Stroke brush gagal"
        if (ok) render()
    }

    fun eraseStroke() {
        if (documentHandle <= 0L || activeLayerId <= 0L) {
            message = "Buat dokumen raster terlebih dahulu"
            return
        }
        val ok = bridge.nativeRasterDrawStroke(
            documentHandle, activeLayerId, 20, 0, 0, 0, 255,
            250f, 60f, 250f, 440f, true
        )
        message = if (ok) "Stroke eraser berhasil diterapkan" else "Stroke eraser gagal"
        if (ok) render()
    }

    fun addLayer() {
        if (documentHandle <= 0L) {
            message = "Buat dokumen raster terlebih dahulu"
            return
        }
        val id = bridge.nativeRasterAddLayer(documentHandle, "Layer baru")
        if (id > 0L) {
            activeLayerId = id
            message = "Layer baru berhasil ditambahkan"
            render()
        } else {
            message = "Gagal menambahkan layer"
        }
    }

    fun toggleUpperLayer() {
        if (documentHandle <= 0L || upperLayerId <= 0L) {
            message = "Layer Aksen belum tersedia"
            return
        }
        val next = !upperLayerVisible
        val ok = bridge.nativeRasterSetLayerVisibility(documentHandle, upperLayerId, next)
        if (ok) {
            upperLayerVisible = next
            message = if (next) "Layer Aksen ditampilkan" else "Layer Aksen disembunyikan"
            render()
        } else {
            message = "Gagal mengubah visibilitas layer"
        }
    }

    Column(
        modifier = Modifier.fillMaxWidth().testTag("raster_document_test_controls"),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Text("Uji Dokumen Raster Native", style = androidx.compose.material3.MaterialTheme.typography.titleMedium)
        Text(
            text = "Menguji dokumen 512×512, layer, brush, eraser, undo/redo, dan compositing Rust.",
            style = androidx.compose.material3.MaterialTheme.typography.bodySmall
        )
        Button(
            onClick = { createSample() },
            modifier = Modifier.fillMaxWidth().testTag("raster_create_sample")
        ) {
            Text("Buat Dokumen Contoh")
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedButton(onClick = { addBrushStroke() }, modifier = Modifier.weight(1f)) {
                Text("Brush")
            }
            OutlinedButton(onClick = { eraseStroke() }, modifier = Modifier.weight(1f)) {
                Text("Eraser")
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedButton(
                onClick = {
                    if (documentHandle > 0L && bridge.nativeRasterUndo(documentHandle)) {
                        message = "Undo berhasil"
                        render()
                    } else message = "Tidak ada operasi untuk di-undo"
                },
                modifier = Modifier.weight(1f).testTag("raster_undo")
            ) { Text("Undo") }
            OutlinedButton(
                onClick = {
                    if (documentHandle > 0L && bridge.nativeRasterRedo(documentHandle)) {
                        message = "Redo berhasil"
                        render()
                    } else message = "Tidak ada operasi untuk di-redo"
                },
                modifier = Modifier.weight(1f).testTag("raster_redo")
            ) { Text("Redo") }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.fillMaxWidth()) {
            OutlinedButton(onClick = { addLayer() }, modifier = Modifier.weight(1f)) {
                Text("Tambah Layer")
            }
            OutlinedButton(onClick = { toggleUpperLayer() }, modifier = Modifier.weight(1f)) {
                Text(if (upperLayerVisible) "Sembunyikan Aksen" else "Tampilkan Aksen")
            }
        }
        OutlinedButton(
            onClick = { render() },
            modifier = Modifier.fillMaxWidth().testTag("raster_render")
        ) {
            Text("Render Dokumen ke GLES2")
        }
        Text(message, style = androidx.compose.material3.MaterialTheme.typography.bodySmall)
    }
}
