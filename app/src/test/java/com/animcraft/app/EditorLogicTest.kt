package com.animcraft.app

import com.animcraft.app.ui.screens.DOCUMENT_SIZE
import com.animcraft.app.ui.screens.EDITOR_COLORS
import com.animcraft.app.ui.screens.EditorLayerOps
import com.animcraft.app.ui.screens.EditorLayerState
import com.animcraft.app.ui.screens.EditorViewportState
import com.animcraft.app.ui.screens.MAX_EDITOR_ZOOM
import com.animcraft.app.ui.screens.MIN_EDITOR_ZOOM
import com.animcraft.app.ui.screens.mapTouchToDocument
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class EditorLogicTest {

    @Test
    fun palet_warna_editor_memiliki_8_warna_valid() {
        assertEquals(8, EDITOR_COLORS.size)
        assertTrue(
            EDITOR_COLORS.all {
                it.label.isNotBlank() &&
                    it.red in 0..255 &&
                    it.green in 0..255 &&
                    it.blue in 0..255
            }
        )
    }

    @Test
    fun viewport_zoom_dan_fit_dibatasi_dengan_benar() {
        var viewport = EditorViewportState()
        repeat(20) { viewport = viewport.zoomIn() }
        assertEquals(MAX_EDITOR_ZOOM, viewport.zoom, 0.0001f)

        repeat(30) { viewport = viewport.zoomOut() }
        assertEquals(MIN_EDITOR_ZOOM, viewport.zoom, 0.0001f)

        val panned = viewport.applyTransform(
            centroidX = 300f,
            centroidY = 200f,
            panDeltaX = 24f,
            panDeltaY = -12f,
            gestureZoom = 2f,
            viewportWidth = 400f,
            viewportHeight = 400f
        )
        assertTrue(panned.zoom in MIN_EDITOR_ZOOM..MAX_EDITOR_ZOOM)
        val fitted = panned.fit()
        assertEquals(1f, fitted.zoom, 0.0001f)
        assertEquals(0f, fitted.panX, 0.0001f)
        assertEquals(0f, fitted.panY, 0.0001f)
    }

    @Test
    fun viewport_transform_mempertahankan_titik_fokus_pinch() {
        val initial = EditorViewportState(zoom = 1f, panX = 0f, panY = 0f)
        val transformed = initial.applyTransform(
            centroidX = 300f,
            centroidY = 100f,
            panDeltaX = 0f,
            panDeltaY = 0f,
            gestureZoom = 2f,
            viewportWidth = 400f,
            viewportHeight = 400f
        )
        // Pusat viewport di (200, 200); fokus relatif (100, -100) diskalakan 2x.
        assertEquals(2f, transformed.zoom, 0.0001f)
        assertEquals(-100f, transformed.panX, 0.0001f)
        assertEquals(100f, transformed.panY, 0.0001f)
    }

    @Test
    fun viewport_transform_mengabaikan_skala_non_finite_atau_nol() {
        val initial = EditorViewportState(zoom = 1.5f, panX = 10f, panY = -5f)
        val withNaN = initial.applyTransform(100f, 100f, 5f, -3f, Float.NaN, 400f, 400f)
        assertEquals(1.5f, withNaN.zoom, 0.0001f)
        assertEquals(15f, withNaN.panX, 0.0001f)
        assertEquals(-8f, withNaN.panY, 0.0001f)

        val withZero = initial.applyTransform(100f, 100f, 0f, 0f, 0f, 400f, 400f)
        assertEquals(1.5f, withZero.zoom, 0.0001f)
    }

    @Test
    fun pemetaan_sentuhan_ke_koordinat_dokumen_akurat_dan_aman() {
        assertNull(mapTouchToDocument(10f, 10f, 0f, 500f))
        assertNull(mapTouchToDocument(10f, 10f, 500f, 0f))

        val center = mapTouchToDocument(250f, 250f, 500f, 500f)
        assertNotNull(center)
        assertEquals(DOCUMENT_SIZE / 2f, center!!.x, 0.001f)
        assertEquals(DOCUMENT_SIZE / 2f, center.y, 0.001f)

        val clampedLow = mapTouchToDocument(-40f, -20f, 500f, 500f)!!
        assertEquals(0f, clampedLow.x, 0.001f)
        assertEquals(0f, clampedLow.y, 0.001f)

        val clampedHigh = mapTouchToDocument(600f, 999f, 500f, 500f)!!
        assertEquals(DOCUMENT_SIZE - 1f, clampedHigh.x, 0.001f)
        assertEquals(DOCUMENT_SIZE - 1f, clampedHigh.y, 0.001f)
    }

    @Test
    fun operasi_layer_reorder_batas_dan_penghapusan_bekerja_benar() {
        val base = listOf(
            EditorLayerState(1L, "Layer 1"),
            EditorLayerState(2L, "Layer 2"),
            EditorLayerState(3L, "Layer 3")
        )

        val movedUp = EditorLayerOps.moveUp(base, 1L)!!
        assertEquals(1, movedUp.second)
        assertEquals(listOf(2L, 1L, 3L), movedUp.first.map { it.id })
        assertNull(EditorLayerOps.moveUp(base, 3L))

        val movedDown = EditorLayerOps.moveDown(base, 3L)!!
        assertEquals(1, movedDown.second)
        assertEquals(listOf(1L, 3L, 2L), movedDown.first.map { it.id })
        assertNull(EditorLayerOps.moveDown(base, 1L))

        val removed = EditorLayerOps.removeById(base, 2L)!!
        assertEquals(listOf(1L, 3L), removed.first.map { it.id })
        assertEquals(1L, removed.second)
        assertNull(EditorLayerOps.removeById(listOf(EditorLayerState(1L, "Layer 1")), 1L))
    }

    @Test
    fun nama_layer_baru_menghindari_duplikat_setelah_hapus() {
        val layers = listOf(
            EditorLayerState(2L, "Layer 2"),
            EditorLayerState(3L, "Layer 3")
        )
        assertEquals("Layer 4", EditorLayerOps.nextLayerName(layers))
    }

    @Test
    fun visibilitas_opacity_dan_rename_menjaga_field_lain() {
        val base = listOf(EditorLayerState(1L, "Sketsa", visible = true, opacity = 255))
        val hidden = EditorLayerOps.setVisibility(base, 1L, false)
        assertEquals(false, hidden.first().visible)

        val translucent = EditorLayerOps.setOpacity(hidden, 1L, 300)
        assertEquals(255, translucent.first().opacity)
        assertEquals(false, translucent.first().visible)

        val renamed = EditorLayerOps.rename(translucent, 1L, "  Line Art  ")!!
        assertEquals("Line Art", renamed.second)
        assertEquals("Line Art", renamed.first.first().name)
        assertEquals(false, renamed.first.first().visible)
        assertNull(EditorLayerOps.rename(base, 1L, "   "))
    }
}
