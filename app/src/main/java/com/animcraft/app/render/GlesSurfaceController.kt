package com.animcraft.app.render

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

/**
 * Mengelola seluruh lifecycle presenter GLES2 pada SATU thread pemilik.
 *
 * Aturan keamanan thread sesuai `docs/android-native-bridge.md`:
 * - Pembuatan presenter, semua operasi render/upload tekstur, dan destroy
 *   hanya dijalankan di dalam [executor] (`HandlerThread` di Android).
 * - Handle lama dihancurkan tepat satu kali dan dibuang sebelum membuat yang baru.
 * - Pemulihan context loss dilakukan melalui destroy → create presenter baru,
 *   maksimal satu kali percobaan ulang per kegagalan agar tidak terjadi loop.
 */
class GlesSurfaceController<S : Any>(
    private val api: NativeGlesApi<S>,
    private val executor: RenderThreadExecutor
) {
    private val _status = MutableStateFlow(
        RendererStatus(ownerThreadName = executor.threadName)
    )
    val status: StateFlow<RendererStatus> = _status.asStateFlow()

    // State berikut hanya boleh dibaca dan diubah pada thread pemilik [executor].
    private var activeHandle: Long = 0L
    private var currentSurface: S? = null
    private var surfaceWidth: Int = 0
    private var surfaceHeight: Int = 0
    private var selectedMode: RendererVisualTestMode = RendererVisualTestMode.CLEAR_FRAME
    private var textureUploaded: Boolean = false
    private var isPaused: Boolean = false
    private var isReleased: Boolean = false
    private var isLibraryLoaded: Boolean = false
    private var hasCreatedBefore: Boolean = false
    private var recreateCount: Int = 0
    private var contextLossRecoveries: Int = 0

    fun onSurfaceAvailable(surface: S, width: Int, height: Int) {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            currentSurface = surface
            surfaceWidth = width
            surfaceHeight = height

            // Buang presenter lama (jika ada) sebelum membuat presenter untuk Surface baru.
            destroyActivePresenterOnOwnerThread()

            if (isPaused) {
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = "Surface siap, tetapi Activity sedang pause",
                    lastError = null
                )
                return@post
            }

            if (createPresenterOnOwnerThread(surface, isRecreation = hasCreatedBefore)) {
                renderCurrentFrameOnOwnerThread(allowRecovery = true)
            }
        }
    }

    fun onSurfaceSizeChanged(width: Int, height: Int) {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            surfaceWidth = width
            surfaceHeight = height

            if (activeHandle != 0L && !isPaused) {
                renderCurrentFrameOnOwnerThread(allowRecovery = true)
            } else {
                emitStatus(
                    lastFrameSucceeded = _status.value.lastFrameSucceeded,
                    statusMessage = "Ukuran Surface diperbarui: ${width}×${height}",
                    lastError = _status.value.lastError
                )
            }
        }
    }

    fun onSurfaceDestroyed() {
        executor.postAndWait {
            assertOwnerThread()
            destroyActivePresenterOnOwnerThread()
            currentSurface = null
            surfaceWidth = 0
            surfaceHeight = 0
            if (!isReleased) {
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = "Surface dihancurkan; presenter dibersihkan",
                    lastError = null
                )
            }
        }
    }

    fun onPause() {
        executor.postAndWait {
            if (isReleased) return@postAndWait
            assertOwnerThread()
            isPaused = true
            destroyActivePresenterOnOwnerThread()
            emitStatus(
                lastFrameSucceeded = null,
                statusMessage = "Activity pause; render dihentikan & presenter dilepas",
                lastError = null
            )
        }
    }

    fun onResume() {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            isPaused = false
            val surface = currentSurface
            if (surface == null) {
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = "Menunggu Surface valid setelah resume",
                    lastError = null
                )
                return@post
            }
            if (activeHandle == 0L) {
                if (createPresenterOnOwnerThread(surface, isRecreation = hasCreatedBefore)) {
                    renderCurrentFrameOnOwnerThread(allowRecovery = true)
                }
            } else {
                renderCurrentFrameOnOwnerThread(allowRecovery = true)
            }
        }
    }

    fun selectMode(mode: RendererVisualTestMode) {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            selectedMode = mode
            if (activeHandle != 0L && !isPaused) {
                renderCurrentFrameOnOwnerThread(allowRecovery = true)
            } else {
                emitStatus(
                    lastFrameSucceeded = _status.value.lastFrameSucceeded,
                    statusMessage = "Mode dipilih: ${modeLabel(mode)} (menunggu presenter aktif)",
                    lastError = _status.value.lastError
                )
            }
        }
    }

    fun requestRender() {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            val surface = currentSurface
            if (isPaused) {
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = "Tidak merender saat Activity sedang pause",
                    lastError = null
                )
                return@post
            }
            if (surface == null) {
                emitStatus(
                    lastFrameSucceeded = false,
                    statusMessage = "Surface belum tersedia",
                    lastError = "Tidak ada Surface valid"
                )
                return@post
            }
            if (activeHandle == 0L && !createPresenterOnOwnerThread(surface, isRecreation = hasCreatedBefore)) {
                return@post
            }
            renderCurrentFrameOnOwnerThread(allowRecovery = true)
        }
    }

    /** Render a CPU raster document on the GLES2 owner thread. */
    fun requestRasterRender(documentHandle: Long) {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            if (documentHandle <= 0L || activeHandle == 0L || isPaused) {
                emitStatus(
                    lastFrameSucceeded = false,
                    statusMessage = "Dokumen raster atau presenter belum siap",
                    lastError = "Pastikan dokumen dibuat dan Surface GLES2 aktif"
                )
                return@post
            }
            try {
                val ok = api.renderRaster(documentHandle, activeHandle, 0f, 0f, 1f, 1f)
                emitStatus(
                    lastFrameSucceeded = ok,
                    statusMessage = if (ok) "Dokumen raster berhasil dikirim ke GLES2" else "Render dokumen raster gagal",
                    lastError = if (ok) null else "nativeRasterRender mengembalikan false"
                )
            } catch (error: UnsatisfiedLinkError) {
                emitStatus(
                    lastFrameSucceeded = false,
                    statusMessage = "Simbol JNI raster render tidak tersedia",
                    lastError = formatError("UnsatisfiedLinkError", error)
                )
            } catch (error: Exception) {
                emitStatus(
                    lastFrameSucceeded = false,
                    statusMessage = "Pemanggilan render raster gagal",
                    lastError = formatError(error::class.java.simpleName, error)
                )
            }
        }
    }

    fun recreatePresenter() {
        executor.post {
            if (isReleased) return@post
            assertOwnerThread()
            val surface = currentSurface
            destroyActivePresenterOnOwnerThread()
            if (surface == null) {
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = "Surface belum tersedia untuk membuat ulang presenter",
                    lastError = null
                )
                return@post
            }
            if (isPaused) {
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = "Presenter lama dilepas; menunggu resume",
                    lastError = null
                )
                return@post
            }
            if (createPresenterOnOwnerThread(surface, isRecreation = true)) {
                renderCurrentFrameOnOwnerThread(allowRecovery = false)
            }
        }
    }

    fun release() {
        executor.postAndWait {
            assertOwnerThread()
            isReleased = true
            destroyActivePresenterOnOwnerThread()
            currentSurface = null
            surfaceWidth = 0
            surfaceHeight = 0
            emitStatus(
                lastFrameSucceeded = null,
                statusMessage = "Renderer dilepas",
                lastError = null
            )
        }
        executor.shutdown()
    }

    private fun createPresenterOnOwnerThread(surface: S, isRecreation: Boolean): Boolean {
        val loadResult = api.ensureLibraryLoaded()
        isLibraryLoaded = loadResult.isLoaded
        if (!loadResult.isLoaded) {
            emitStatus(
                lastFrameSucceeded = false,
                statusMessage = "Library native gagal dimuat",
                lastError = loadResult.diagnosticMessage
            )
            return false
        }

        return try {
            val newHandle = api.createSurface(surface)
            if (newHandle <= 0L) {
                emitStatus(
                    lastFrameSucceeded = false,
                    statusMessage = "Gagal membuat presenter GLES2 (handle = 0)",
                    lastError = "nativeCreateGlesSurface mengembalikan 0"
                )
                false
            } else {
                activeHandle = newHandle
                textureUploaded = false
                hasCreatedBefore = true
                if (isRecreation) {
                    recreateCount += 1
                }
                emitStatus(
                    lastFrameSucceeded = null,
                    statusMessage = if (isRecreation) {
                        "Presenter GLES2 dibuat ulang"
                    } else {
                        "Presenter GLES2 berhasil dibuat"
                    },
                    lastError = null
                )
                true
            }
        } catch (error: UnsatisfiedLinkError) {
            emitStatus(
                lastFrameSucceeded = false,
                statusMessage = "Gagal memanggil nativeCreateGlesSurface",
                lastError = formatError("UnsatisfiedLinkError", error)
            )
            false
        } catch (error: Exception) {
            emitStatus(
                lastFrameSucceeded = false,
                statusMessage = "Gagal membuat presenter GLES2",
                lastError = formatError(error::class.java.simpleName, error)
            )
            false
        }
    }

    private fun renderCurrentFrameOnOwnerThread(allowRecovery: Boolean) {
        val handle = activeHandle
        if (handle == 0L) return

        val attemptError: String?
        val succeeded = try {
            when (selectedMode) {
                RendererVisualTestMode.CLEAR_FRAME -> {
                    val color = RendererTestPatterns.clearColor
                    api.renderClearFrame(handle, color[0], color[1], color[2], color[3])
                }

                RendererVisualTestMode.COLORED_RECT -> {
                    val rect = RendererTestPatterns.coloredRect
                    api.renderRect(
                        handle,
                        rect.x,
                        rect.y,
                        rect.width,
                        rect.height,
                        rect.r,
                        rect.g,
                        rect.b,
                        rect.a
                    )
                }

                RendererVisualTestMode.INDEXED_BATCH -> {
                    api.renderBatch(
                        handle,
                        RendererTestPatterns.batchVertices,
                        RendererTestPatterns.batchIndices
                    )
                }

                RendererVisualTestMode.RGBA8_TEXTURE -> {
                    val uploadedOk = if (textureUploaded) {
                        true
                    } else {
                        val pixels = RendererTestPatterns.createTestTextureRgba8()
                        api.uploadTextureRgba8(
                            handle,
                            RendererTestPatterns.TEXTURE_WIDTH,
                            RendererTestPatterns.TEXTURE_HEIGHT,
                            pixels
                        ).also { ok ->
                            textureUploaded = ok
                        }
                    }
                    if (!uploadedOk) {
                        false
                    } else {
                        api.renderTexture(
                            handle,
                            RendererTestPatterns.TEXTURE_X,
                            RendererTestPatterns.TEXTURE_Y,
                            RendererTestPatterns.TEXTURE_DRAW_WIDTH,
                            RendererTestPatterns.TEXTURE_DRAW_HEIGHT
                        )
                    }
                }
            }.also {
                // Pastikan error detail hanya diisi bila gagal.
            }
        } catch (error: UnsatisfiedLinkError) {
            emitStatus(
                lastFrameSucceeded = false,
                statusMessage = "Simbol JNI render tidak tersedia",
                lastError = formatError("UnsatisfiedLinkError", error)
            )
            return
        } catch (error: Exception) {
            return handleRenderFailure(
                reason = formatError(error::class.java.simpleName, error),
                allowRecovery = allowRecovery
            )
        }

        attemptError = if (succeeded) null else {
            "Operasi ${modeLabel(selectedMode)} mengembalikan false (kemungkinan EGL context lost atau Surface tidak valid)"
        }

        if (succeeded) {
            emitStatus(
                lastFrameSucceeded = true,
                statusMessage = "Frame ${modeLabel(selectedMode)} dikirim ke GLES2",
                lastError = null
            )
        } else {
            handleRenderFailure(
                reason = attemptError ?: "Render gagal",
                allowRecovery = allowRecovery
            )
        }
    }

    private fun handleRenderFailure(reason: String, allowRecovery: Boolean) {
        val surface = currentSurface
        if (!allowRecovery || surface == null || isPaused || isReleased) {
            destroyActivePresenterOnOwnerThread()
            emitStatus(
                lastFrameSucceeded = false,
                statusMessage = "Render gagal; presenter lama dihancurkan",
                lastError = reason
            )
            return
        }

        // Pemulihan context loss: destroy presenter lama → create baru pada thread pemilik.
        destroyActivePresenterOnOwnerThread()
        contextLossRecoveries += 1
        emitStatus(
            lastFrameSucceeded = false,
            statusMessage = "Mencoba pemulihan context loss (destroy → create)",
            lastError = reason
        )

        if (createPresenterOnOwnerThread(surface, isRecreation = true)) {
            renderCurrentFrameOnOwnerThread(allowRecovery = false)
        }
    }

    private fun destroyActivePresenterOnOwnerThread() {
        val handle = activeHandle
        if (handle == 0L) return
        activeHandle = 0L
        textureUploaded = false
        try {
            api.destroySurface(handle)
        } catch (_: UnsatisfiedLinkError) {
            // Hindari crash saat membersihkan handle jika simbol gagal ditautkan.
        } catch (_: Exception) {
            // Hindari crash pada jalur cleanup lifecycle.
        }
    }

    private fun emitStatus(
        lastFrameSucceeded: Boolean?,
        statusMessage: String,
        lastError: String?
    ) {
        _status.value = RendererStatus(
            isLibraryLoaded = isLibraryLoaded,
            isSurfaceAvailable = currentSurface != null,
            isPresenterReady = activeHandle != 0L,
            isPaused = isPaused,
            activeHandleId = activeHandle,
            surfaceWidth = surfaceWidth,
            surfaceHeight = surfaceHeight,
            selectedMode = selectedMode,
            lastFrameSucceeded = lastFrameSucceeded,
            textureUploaded = textureUploaded,
            recreateCount = recreateCount,
            contextLossRecoveries = contextLossRecoveries,
            ownerThreadName = executor.threadName,
            statusMessage = statusMessage,
            lastError = lastError
        )
    }

    private fun assertOwnerThread() {
        check(executor.isOwnerThread()) {
            "Operasi presenter GLES2 harus dijalankan pada thread pemilik '${executor.threadName}'"
        }
    }

    private fun modeLabel(mode: RendererVisualTestMode): String = when (mode) {
        RendererVisualTestMode.CLEAR_FRAME -> "Clear Frame"
        RendererVisualTestMode.COLORED_RECT -> "Rectangle"
        RendererVisualTestMode.INDEXED_BATCH -> "Indexed Batch"
        RendererVisualTestMode.RGBA8_TEXTURE -> "Tekstur RGBA8"
    }

    private fun formatError(type: String, error: Throwable): String {
        val detail = error.message?.takeIf { it.isNotBlank() }
        return if (detail != null) "$type: $detail" else type
    }
}
