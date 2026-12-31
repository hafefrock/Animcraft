package com.animcraft.app.render

import android.os.Handler
import android.os.HandlerThread
import android.view.Surface
import android.view.SurfaceHolder
import com.animcraft.app.NativeBridge
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.flow.StateFlow

/**
 * Implementasi [NativeGlesApi] yang memanggil metode JNI asli pada [NativeBridge].
 */
class AndroidNativeGlesApi(
    private val bridge: NativeBridge = NativeBridge()
) : NativeGlesApi<Surface> {

    override fun ensureLibraryLoaded(): NativeBridge.LoadResult = bridge.ensureLibraryLoaded()

    override fun createSurface(surface: Surface): Long = bridge.nativeCreateGlesSurface(surface)

    override fun renderClearFrame(handle: Long, r: Float, g: Float, b: Float, a: Float): Boolean =
        bridge.nativeRenderClearFrame(handle, r, g, b, a)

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
    ): Boolean = bridge.nativeRenderRect(handle, x, y, width, height, r, g, b, a)

    override fun renderBatch(handle: Long, vertices: FloatArray, indices: IntArray): Boolean =
        bridge.nativeRenderBatch(handle, vertices, indices)

    override fun uploadTextureRgba8(
        handle: Long,
        width: Int,
        height: Int,
        pixels: ByteArray
    ): Boolean = bridge.nativeUploadTextureRgba8(handle, width, height, pixels)

    override fun renderTexture(
        handle: Long,
        x: Float,
        y: Float,
        width: Float,
        height: Float
    ): Boolean = bridge.nativeRenderTexture(handle, x, y, width, height)

    override fun renderRaster(documentHandle: Long, surfaceHandle: Long, x: Float, y: Float, width: Float, height: Float): Boolean =
        bridge.nativeRasterRender(documentHandle, surfaceHandle, x, y, width, height)

    override fun destroySurface(handle: Long) {
        bridge.nativeDestroyGlesSurface(handle)
    }
}

/**
 * Executor berbasis [HandlerThread] khusus untuk menjamin pembuatan, render,
 * dan destroy presenter GLES2 terjadi pada thread pemilik yang sama.
 */
class HandlerThreadRenderExecutor(
    override val threadName: String = "AnimcraftGlesRender"
) : RenderThreadExecutor {

    private val handlerThread: HandlerThread = HandlerThread(threadName).apply { start() }
    private val handler: Handler = Handler(handlerThread.looper)

    override fun post(task: () -> Unit) {
        handler.post(task)
    }

    override fun postAndWait(timeoutMs: Long, task: () -> Unit) {
        if (isOwnerThread()) {
            task()
            return
        }
        val latch = CountDownLatch(1)
        val posted = handler.post {
            try {
                task()
            } finally {
                latch.countDown()
            }
        }
        if (!posted) return
        try {
            latch.await(timeoutMs, TimeUnit.MILLISECONDS)
        } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
        }
    }

    override fun isOwnerThread(): Boolean = Thread.currentThread() === handlerThread

    override fun shutdown() {
        // quitSafely memastikan task destroy yang sudah diantrekan selesai
        // pada thread pemilik sebelum thread berhenti.
        handlerThread.quitSafely()
    }
}

/**
 * Host Android yang menghubungkan [SurfaceHolder.Callback] dengan [GlesSurfaceController].
 */
class AndroidGlesSurfaceHost(
    bridge: NativeBridge = NativeBridge()
) {
    private val executor = HandlerThreadRenderExecutor()
    private val controller = GlesSurfaceController(
        api = AndroidNativeGlesApi(bridge),
        executor = executor
    )

    val status: StateFlow<RendererStatus> = controller.status

    val surfaceCallback: SurfaceHolder.Callback = object : SurfaceHolder.Callback {
        override fun surfaceCreated(holder: SurfaceHolder) {
            val surface = holder.surface ?: return
            if (!surface.isValid) return
            val frame = holder.surfaceFrame
            controller.onSurfaceAvailable(surface, frame.width(), frame.height())
        }

        override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
            controller.onSurfaceSizeChanged(width, height)
        }

        override fun surfaceDestroyed(holder: SurfaceHolder) {
            controller.onSurfaceDestroyed()
        }
    }

    fun selectMode(mode: RendererVisualTestMode) = controller.selectMode(mode)

    fun requestRender() = controller.requestRender()

    fun requestRasterRender(documentHandle: Long) = controller.requestRasterRender(documentHandle)

    fun recreatePresenter() = controller.recreatePresenter()

    fun onPause() = controller.onPause()

    fun onResume() = controller.onResume()

    fun release() = controller.release()
}
