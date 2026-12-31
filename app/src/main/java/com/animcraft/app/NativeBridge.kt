package com.animcraft.app

import android.view.Surface
import com.animcraft.app.core.AnimcraftCore

/**
 * Kontrak batas native Android untuk Animcraft.
 *
 * Mempertahankan nama paket, kelas, dan simbol JNI sesuai dokumen
 * `docs/android-native-bridge.md`:
 * - `Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion`
 * - `Java_com_animcraft_app_NativeBridge_nativeCreateGlesSurface`
 * - `Java_com_animcraft_app_NativeBridge_nativeRenderClearFrame`
 * - `Java_com_animcraft_app_NativeBridge_nativeRenderRect`
 * - `Java_com_animcraft_app_NativeBridge_nativeRenderBatch`
 * - `Java_com_animcraft_app_NativeBridge_nativeUploadTextureRgba8`
 * - `Java_com_animcraft_app_NativeBridge_nativeRenderTexture`
 * - `Java_com_animcraft_app_NativeBridge_nativeDestroyGlesSurface`
 *
 * Kelas ini memuat `libanimcraft_android.so` secara aman, menangkap
 * [UnsatisfiedLinkError], [SecurityException], maupun [Exception] lainnya,
 * dan memisahkan status pemuatan, pemanggilan, dan versi yang dikembalikan Rust.
 */
class NativeBridge(
    private val loadLibraryAction: () -> LoadResult = { cachedLoadResult },
    private val invokeNativeVersion: (() -> Int)? = null
) {

    enum class Source {
        NATIVE_JNI,
        KOTLIN_FALLBACK
    }

    data class LoadResult(
        val isLoaded: Boolean,
        val errorType: String? = null,
        val errorMessage: String? = null
    ) {
        val diagnosticMessage: String?
            get() = if (isLoaded) {
                null
            } else {
                listOfNotNull(errorType, errorMessage)
                    .joinToString(": ")
                    .ifBlank { "Library native gagal dimuat tanpa detail tambahan" }
            }
    }

    data class VersionCheckResult(
        val version: Int,
        val source: Source,
        val isLibraryLoaded: Boolean,
        val isCallSucceeded: Boolean,
        val rustFormatVersion: Int?,
        val loadError: String? = null,
        val callError: String? = null
    ) {
        val fallbackFormatVersion: Int = AnimcraftCore.PROJECT_FORMAT_VERSION
    }

    external fun nativeProjectFormatVersion(): Int

    /**
     * Membuat presenter EGL/GLES2 dari Android [Surface].
     * Mengembalikan handle opaque > 0 jika berhasil, atau 0 jika gagal.
     * Wajib dipanggil pada thread render pemilik.
     */
    external fun nativeCreateGlesSurface(surface: Surface): Long

    /**
     * Membersihkan dan menyajikan satu frame warna solid.
     * Kanal warna dijepit ke [0, 1] di sisi Rust.
     */
    external fun nativeRenderClearFrame(
        handle: Long,
        r: Float,
        g: Float,
        b: Float,
        a: Float
    ): Boolean

    /**
     * Menggambar satu rectangle berwarna pada koordinat ternormalisasi [0, 1]
     * dengan titik asal kiri atas.
     */
    external fun nativeRenderRect(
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

    /**
     * Menggambar satu indexed batch 2D.
     * Tiap vertex terdiri dari 6 float berurutan: `x, y, r, g, b, a`
     * dengan posisi NDC dan warna [0, 1].
     */
    external fun nativeRenderBatch(
        handle: Long,
        vertices: FloatArray,
        indices: IntArray
    ): Boolean

    /**
     * Mengunggah piksel RGBA8 tightly packed (`width * height * 4` byte)
     * baris atas ke bawah ke tekstur GLES2 milik presenter.
     */
    external fun nativeUploadTextureRgba8(
        handle: Long,
        width: Int,
        height: Int,
        pixels: ByteArray
    ): Boolean

    /**
     * Menggambar tekstur terakhir yang berhasil diunggah pada batas
     * ternormalisasi dengan titik asal kiri atas.
     */
    external fun nativeRenderTexture(
        handle: Long,
        x: Float,
        y: Float,
        width: Float,
        height: Float
    ): Boolean

    /**
     * Menghancurkan presenter dan melepas resource EGL/ANativeWindow.
     * Wajib dipanggil tepat satu kali pada thread pembuat handle.
     */
    external fun nativeDestroyGlesSurface(handle: Long)

    fun ensureLibraryLoaded(): LoadResult {
        return try {
            loadLibraryAction()
        } catch (error: UnsatisfiedLinkError) {
            LoadResult(
                isLoaded = false,
                errorType = error::class.java.simpleName,
                errorMessage = error.message
            )
        } catch (error: SecurityException) {
            LoadResult(
                isLoaded = false,
                errorType = error::class.java.simpleName,
                errorMessage = error.message
            )
        } catch (error: Exception) {
            LoadResult(
                isLoaded = false,
                errorType = error::class.java.simpleName,
                errorMessage = error.message
            )
        }
    }

    fun projectFormatVersion(): VersionCheckResult {
        val loadResult = ensureLibraryLoaded()

        if (!loadResult.isLoaded) {
            return VersionCheckResult(
                version = AnimcraftCore.PROJECT_FORMAT_VERSION,
                source = Source.KOTLIN_FALLBACK,
                isLibraryLoaded = false,
                isCallSucceeded = false,
                rustFormatVersion = null,
                loadError = loadResult.diagnosticMessage,
                callError = null
            )
        }

        return try {
            val nativeVersion = invokeNativeVersion?.invoke() ?: nativeProjectFormatVersion()
            VersionCheckResult(
                version = nativeVersion,
                source = Source.NATIVE_JNI,
                isLibraryLoaded = true,
                isCallSucceeded = true,
                rustFormatVersion = nativeVersion,
                loadError = null,
                callError = null
            )
        } catch (error: UnsatisfiedLinkError) {
            VersionCheckResult(
                version = AnimcraftCore.PROJECT_FORMAT_VERSION,
                source = Source.KOTLIN_FALLBACK,
                isLibraryLoaded = true,
                isCallSucceeded = false,
                rustFormatVersion = null,
                loadError = null,
                callError = formatThrowable("UnsatisfiedLinkError", error)
            )
        } catch (error: Exception) {
            VersionCheckResult(
                version = AnimcraftCore.PROJECT_FORMAT_VERSION,
                source = Source.KOTLIN_FALLBACK,
                isLibraryLoaded = true,
                isCallSucceeded = false,
                rustFormatVersion = null,
                loadError = null,
                callError = formatThrowable(error::class.java.simpleName, error)
            )
        }
    }

    companion object {
        const val LIBRARY_NAME: String = "animcraft_android"
        const val PACKAGE_NAME: String = "com.animcraft.app"
        const val CLASS_NAME: String = "NativeBridge"
        const val METHOD_SIGNATURE: String = "nativeProjectFormatVersion(): Int"
        const val JNI_SYMBOL: String =
            "Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion"

        val RENDERER_JNI_SYMBOLS: List<String> = listOf(
            "Java_com_animcraft_app_NativeBridge_nativeCreateGlesSurface",
            "Java_com_animcraft_app_NativeBridge_nativeRenderClearFrame",
            "Java_com_animcraft_app_NativeBridge_nativeRenderRect",
            "Java_com_animcraft_app_NativeBridge_nativeRenderBatch",
            "Java_com_animcraft_app_NativeBridge_nativeUploadTextureRgba8",
            "Java_com_animcraft_app_NativeBridge_nativeRenderTexture",
            "Java_com_animcraft_app_NativeBridge_nativeDestroyGlesSurface"
        )

        private val cachedLoadResult: LoadResult by lazy {
            try {
                System.loadLibrary(LIBRARY_NAME)
                LoadResult(isLoaded = true)
            } catch (error: UnsatisfiedLinkError) {
                LoadResult(
                    isLoaded = false,
                    errorType = error::class.java.simpleName,
                    errorMessage = error.message
                )
            } catch (error: SecurityException) {
                LoadResult(
                    isLoaded = false,
                    errorType = error::class.java.simpleName,
                    errorMessage = error.message
                )
            } catch (error: Exception) {
                LoadResult(
                    isLoaded = false,
                    errorType = error::class.java.simpleName,
                    errorMessage = error.message
                )
            }
        }

        val isNativeLibraryLoaded: Boolean
            get() = cachedLoadResult.isLoaded

        private fun formatThrowable(typeName: String, error: Throwable): String {
            val detail = error.message?.takeIf { it.isNotBlank() }
            return if (detail != null) "$typeName: $detail" else typeName
        }
    }
}
