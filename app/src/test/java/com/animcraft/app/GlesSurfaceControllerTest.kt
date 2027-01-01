package com.animcraft.app

import com.animcraft.app.render.GlesSurfaceController
import com.animcraft.app.render.NativeGlesApi
import com.animcraft.app.render.RenderThreadExecutor
import com.animcraft.app.render.RendererTestPatterns
import com.animcraft.app.render.RendererVisualTestMode
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Pengujian JVM untuk kontrak JNI renderer, data pola uji visual, dan mesin
 * lifecycle [GlesSurfaceController]. Pengujian ini TIDAK membuktikan rendering
 * GLES2 atau JNI sungguhan pada perangkat Android.
 */
class GlesSurfaceControllerTest {

    private class FakeSurface(val id: String)

    private class InlineOwnerExecutor : RenderThreadExecutor {
        override val threadName: String = "TestRenderOwner"
        private var inOwnerCall: Boolean = false
        var shutdownCount: Int = 0

        override fun post(task: () -> Unit) {
            runOnOwner(task)
        }

        override fun postAndWait(timeoutMs: Long, task: () -> Unit) {
            runOnOwner(task)
        }

        override fun isOwnerThread(): Boolean = inOwnerCall

        override fun shutdown() {
            shutdownCount += 1
        }

        private fun runOnOwner(task: () -> Unit) {
            val previous = inOwnerCall
            inOwnerCall = true
            try {
                task()
            } finally {
                inOwnerCall = previous
            }
        }
    }

    private class RecordingGlesApi(
        private val executor: InlineOwnerExecutor
    ) : NativeGlesApi<FakeSurface> {
        var nextHandle: Long = 1L
        var loadResult: NativeBridge.LoadResult = NativeBridge.LoadResult(isLoaded = true)
        var createAction: ((FakeSurface) -> Long)? = null
        var renderResults: MutableList<Boolean> = mutableListOf()
        var uploadResult: Boolean = true
        var allCallsOnOwnerThread: Boolean = true
        val events: MutableList<String> = mutableListOf()

        private fun record(event: String) {
            if (!executor.isOwnerThread()) {
                allCallsOnOwnerThread = false
            }
            events.add(event)
        }

        private fun consumeRenderResult(): Boolean {
            return if (renderResults.isNotEmpty()) renderResults.removeAt(0) else true
        }

        override fun ensureLibraryLoaded(): NativeBridge.LoadResult = loadResult

        override fun createSurface(surface: FakeSurface): Long {
            val custom = createAction
            val handle = if (custom != null) custom(surface) else nextHandle++
            record("create:${surface.id}:$handle")
            return handle
        }

        override fun renderClearFrame(handle: Long, r: Float, g: Float, b: Float, a: Float): Boolean {
            record("clear:$handle")
            return consumeRenderResult()
        }

        override fun renderRect(
            handle: Long,
            x: Float,
            y: Float,
            width: Float,
            height: Float,
            r: Float,
            g: Float,
            b: Float,
            a: Float
        ): Boolean {
            record("rect:$handle")
            return consumeRenderResult()
        }

        override fun renderBatch(handle: Long, vertices: FloatArray, indices: IntArray): Boolean {
            record("batch:$handle:${vertices.size}:${indices.size}")
            return consumeRenderResult()
        }

        override fun uploadTextureRgba8(
            handle: Long,
            width: Int,
            height: Int,
            pixels: ByteArray
        ): Boolean {
            record("upload:$handle:${width}x$height:${pixels.size}")
            return uploadResult
        }

        override fun renderTexture(
            handle: Long,
            x: Float,
            y: Float,
            width: Float,
            height: Float
        ): Boolean {
            record("texture:$handle")
            return consumeRenderResult()
        }

        override fun renderRaster(
            documentHandle: Long,
            surfaceHandle: Long,
            x: Float,
            y: Float,
            width: Float,
            height: Float
        ): Boolean {
            record("raster:$documentHandle:$surfaceHandle")
            return consumeRenderResult()
        }

        override fun destroySurface(handle: Long) {
            record("destroy:$handle")
        }
    }

    @Test
    fun daftar_simbol_jni_renderer_cocok_persis_dengan_rust() {
        val expected = listOf(
            "Java_com_animcraft_app_NativeBridge_nativeCreateGlesSurface",
            "Java_com_animcraft_app_NativeBridge_nativeRenderClearFrame",
            "Java_com_animcraft_app_NativeBridge_nativeRenderRect",
            "Java_com_animcraft_app_NativeBridge_nativeRenderBatch",
            "Java_com_animcraft_app_NativeBridge_nativeUploadTextureRgba8",
            "Java_com_animcraft_app_NativeBridge_nativeRenderTexture",
            "Java_com_animcraft_app_NativeBridge_nativeDestroyGlesSurface"
        )
        assertEquals(expected, NativeBridge.RENDERER_JNI_SYMBOLS)
    }

    @Test
    fun daftar_simbol_jni_raster_cocok_dengan_kontrak_rust() {
        val expected = listOf(
            "Java_com_animcraft_app_NativeBridge_nativeCreateRasterDocument",
            "Java_com_animcraft_app_NativeBridge_nativeDestroyRasterDocument",
            "Java_com_animcraft_app_NativeBridge_nativeRasterAddLayer",
            "Java_com_animcraft_app_NativeBridge_nativeRasterRemoveLayer",
            "Java_com_animcraft_app_NativeBridge_nativeRasterMoveLayer",
            "Java_com_animcraft_app_NativeBridge_nativeRasterRenameLayer",
            "Java_com_animcraft_app_NativeBridge_nativeRasterSetLayerVisibility",
            "Java_com_animcraft_app_NativeBridge_nativeRasterSetLayerOpacity",
            "Java_com_animcraft_app_NativeBridge_nativeRasterDrawStroke",
            "Java_com_animcraft_app_NativeBridge_nativeRasterDrawPolyline",
            "Java_com_animcraft_app_NativeBridge_nativeRasterUndo",
            "Java_com_animcraft_app_NativeBridge_nativeRasterRedo",
            "Java_com_animcraft_app_NativeBridge_nativeRasterRender"
        )
        assertEquals(expected, NativeBridge.RASTER_JNI_SYMBOLS)
    }

    @Test
    fun data_uji_batch_dan_tekstur_memenuhi_kontrak_rust() {
        assertEquals(4, RendererTestPatterns.clearColor.size)
        assertTrue(RendererTestPatterns.clearColor.all { it.isFinite() && it in 0f..1f })

        val rect = RendererTestPatterns.coloredRect
        assertTrue(rect.width > 0f && rect.height > 0f)
        assertTrue(listOf(rect.r, rect.g, rect.b, rect.a).all { it in 0f..1f })

        val vertices = RendererTestPatterns.batchVertices
        val indices = RendererTestPatterns.batchIndices
        assertTrue(vertices.isNotEmpty() && vertices.size % 6 == 0)
        assertTrue(indices.isNotEmpty() && indices.size % 3 == 0)
        val vertexCount = vertices.size / 6
        assertTrue(indices.all { it in 0 until vertexCount })
        for (i in 0 until vertexCount) {
            val base = i * 6
            assertTrue(vertices[base] in -1f..1f)
            assertTrue(vertices[base + 1] in -1f..1f)
            assertTrue(vertices[base + 2] in 0f..1f)
            assertTrue(vertices[base + 3] in 0f..1f)
            assertTrue(vertices[base + 4] in 0f..1f)
            assertTrue(vertices[base + 5] in 0f..1f)
        }

        val pixels = RendererTestPatterns.createTestTextureRgba8()
        assertEquals(
            RendererTestPatterns.TEXTURE_WIDTH * RendererTestPatterns.TEXTURE_HEIGHT * 4,
            pixels.size
        )
    }

    @Test
    fun lifecycle_surface_mode_pause_resume_dan_release_selalu_pada_thread_pemilik() {
        val executor = InlineOwnerExecutor()
        val api = RecordingGlesApi(executor)
        val controller = GlesSurfaceController(api, executor)

        controller.onSurfaceAvailable(FakeSurface("s1"), 720, 480)
        assertTrue(controller.status.value.isPresenterReady)
        assertEquals(1L, controller.status.value.activeHandleId)
        assertEquals(true, controller.status.value.lastFrameSucceeded)

        controller.onSurfaceSizeChanged(1080, 600)
        assertEquals(1080, controller.status.value.surfaceWidth)
        assertEquals(600, controller.status.value.surfaceHeight)

        controller.selectMode(RendererVisualTestMode.COLORED_RECT)
        controller.selectMode(RendererVisualTestMode.INDEXED_BATCH)
        controller.selectMode(RendererVisualTestMode.RGBA8_TEXTURE)
        controller.requestRender()

        // Tekstur diunggah tepat satu kali untuk presenter aktif.
        assertEquals(1, api.events.count { it.startsWith("upload:1:") })
        assertEquals(2, api.events.count { it == "texture:1" })

        controller.onPause()
        assertFalse(controller.status.value.isPresenterReady)
        assertTrue(controller.status.value.isPaused)
        assertEquals(1, api.events.count { it == "destroy:1" })

        controller.onResume()
        assertTrue(controller.status.value.isPresenterReady)
        assertEquals(2L, controller.status.value.activeHandleId)
        assertEquals(1, controller.status.value.recreateCount)

        controller.onSurfaceDestroyed()
        assertFalse(controller.status.value.isPresenterReady)
        assertFalse(controller.status.value.isSurfaceAvailable)
        assertEquals(1, api.events.count { it == "destroy:2" })

        controller.release()
        assertEquals(1, executor.shutdownCount)
        // Tidak ada double-destroy setelah onSurfaceDestroyed.
        assertEquals(1, api.events.count { it == "destroy:2" })
        assertTrue(api.allCallsOnOwnerThread)
    }

    @Test
    fun raster_document_dirender_pada_thread_pemilik_dan_dipertahankan_saat_resume() {
        val executor = InlineOwnerExecutor()
        val api = RecordingGlesApi(executor)
        val controller = GlesSurfaceController(api, executor)

        controller.onSurfaceAvailable(FakeSurface("s1"), 512, 512)
        controller.requestRasterRender(77L)
        assertTrue(api.events.contains("raster:77:1"))
        assertEquals(RendererVisualTestMode.RASTER_DOCUMENT, controller.status.value.selectedMode)

        controller.onPause()
        controller.onResume()
        assertTrue(api.events.contains("raster:77:2"))
        assertTrue(api.allCallsOnOwnerThread)
        controller.release()
    }

    @Test
    fun context_loss_menghancurkan_presenter_lama_dan_membuat_ulang_sekali() {
        val executor = InlineOwnerExecutor()
        val api = RecordingGlesApi(executor)
        val controller = GlesSurfaceController(api, executor)

        controller.onSurfaceAvailable(FakeSurface("s1"), 800, 600)
        api.renderResults.add(false) // Simulasikan EGL_CONTEXT_LOST pada handle 1
        api.renderResults.add(true)  // Pemulihan berhasil pada handle 2

        controller.selectMode(RendererVisualTestMode.COLORED_RECT)

        assertEquals(listOf(
            "create:s1:1",
            "clear:1",
            "rect:1",
            "destroy:1",
            "create:s1:2",
            "rect:2"
        ), api.events)
        assertEquals(2L, controller.status.value.activeHandleId)
        assertEquals(1, controller.status.value.contextLossRecoveries)
        assertEquals(true, controller.status.value.lastFrameSucceeded)
        assertTrue(api.allCallsOnOwnerThread)
    }

    @Test
    fun gagal_pemulihan_context_loss_tidak_menyebabkan_loop_atau_crash() {
        val executor = InlineOwnerExecutor()
        val api = RecordingGlesApi(executor)
        val controller = GlesSurfaceController(api, executor)

        controller.onSurfaceAvailable(FakeSurface("s1"), 800, 600)
        api.renderResults.add(false) // Handle 1 gagal
        api.renderResults.add(false) // Handle 2 hasil pemulihan juga gagal

        controller.selectMode(RendererVisualTestMode.COLORED_RECT)

        assertFalse(controller.status.value.isPresenterReady)
        assertEquals(0L, controller.status.value.activeHandleId)
        assertEquals(false, controller.status.value.lastFrameSucceeded)
        assertEquals(1, controller.status.value.contextLossRecoveries)
        assertNotNull(controller.status.value.lastError)
        assertEquals(1, api.events.count { it == "destroy:1" })
        assertEquals(1, api.events.count { it == "destroy:2" })
    }

    @Test
    fun error_unsatisfied_link_saat_load_atau_create_ditangani_tanpa_crash() {
        val executor = InlineOwnerExecutor()
        val api = RecordingGlesApi(executor).apply {
            loadResult = NativeBridge.LoadResult(
                isLoaded = false,
                errorType = "UnsatisfiedLinkError",
                errorMessage = "missing library"
            )
        }
        val controller = GlesSurfaceController(api, executor)
        controller.onSurfaceAvailable(FakeSurface("s1"), 640, 480)

        assertFalse(controller.status.value.isPresenterReady)
        assertEquals(0, api.events.size)
        assertTrue(controller.status.value.lastError?.contains("UnsatisfiedLinkError") == true)

        api.loadResult = NativeBridge.LoadResult(isLoaded = true)
        api.createAction = { throw UnsatisfiedLinkError("missing symbol") }
        controller.requestRender()

        assertFalse(controller.status.value.isPresenterReady)
        assertTrue(controller.status.value.lastError?.contains("UnsatisfiedLinkError") == true)
    }
}
