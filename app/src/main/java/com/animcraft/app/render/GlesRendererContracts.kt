package com.animcraft.app.render

import com.animcraft.app.NativeBridge

enum class RendererVisualTestMode {
    CLEAR_FRAME,
    COLORED_RECT,
    INDEXED_BATCH,
    RGBA8_TEXTURE,
    RASTER_DOCUMENT
}

/**
 * Abstraksi tipis di atas metode native GLES2 pada [NativeBridge].
 * Memungkinkan pengujian lifecycle controller di JVM tanpa membuat `.so` tiruan.
 */
interface NativeGlesApi<S : Any> {
    fun ensureLibraryLoaded(): NativeBridge.LoadResult
    fun createSurface(surface: S): Long
    fun renderClearFrame(handle: Long, r: Float, g: Float, b: Float, a: Float): Boolean
    fun renderRect(
        handle: Long,
        x: Float,
        y: Float,
        width: Float,
        height: Float,
        r: Float,
        g: Float,
        b: Float,
        a: Float
    ): Boolean
    fun renderBatch(handle: Long, vertices: FloatArray, indices: IntArray): Boolean
    fun uploadTextureRgba8(handle: Long, width: Int, height: Int, pixels: ByteArray): Boolean
    fun renderTexture(handle: Long, x: Float, y: Float, width: Float, height: Float): Boolean
    fun renderRaster(documentHandle: Long, surfaceHandle: Long, x: Float, y: Float, width: Float, height: Float): Boolean = false
    fun destroySurface(handle: Long)
}

/**
 * Abstraksi executor satu thread pemilik (`HandlerThread` di Android).
 */
interface RenderThreadExecutor {
    val threadName: String
    fun post(task: () -> Unit)
    fun postAndWait(timeoutMs: Long = 2000L, task: () -> Unit) {
        post(task)
    }
    fun isOwnerThread(): Boolean
    fun shutdown()
}

/**
 * Status diagnostik renderer GLES2 yang ditampilkan pada UI.
 */
data class RendererStatus(
    val isLibraryLoaded: Boolean = false,
    val isSurfaceAvailable: Boolean = false,
    val isPresenterReady: Boolean = false,
    val isPaused: Boolean = false,
    val activeHandleId: Long = 0L,
    val surfaceWidth: Int = 0,
    val surfaceHeight: Int = 0,
    val selectedMode: RendererVisualTestMode = RendererVisualTestMode.CLEAR_FRAME,
    val lastFrameSucceeded: Boolean? = null,
    val textureUploaded: Boolean = false,
    val recreateCount: Int = 0,
    val contextLossRecoveries: Int = 0,
    val ownerThreadName: String? = null,
    val statusMessage: String = "Menunggu Surface Android",
    val lastError: String? = null
)
