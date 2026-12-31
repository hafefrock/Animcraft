package com.animcraft.app

import com.animcraft.app.core.AnimcraftCore

/**
 * Kontrak batas native Android untuk Animcraft.
 *
 * Mempertahankan nama paket, kelas, dan simbol JNI sesuai dokumen
 * `docs/android-native-bridge.md`:
 * `Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion`.
 *
 * Kelas ini memuat `libanimcraft_android.so` secara aman, menangkap
 * [UnsatisfiedLinkError], [SecurityException], maupun [Exception] lainnya,
 * dan memisahkan status:
 * 1. Pemuatan library native (`isLibraryLoaded`)
 * 2. Pemanggilan metode JNI (`isCallSucceeded`)
 * 3. Nilai versi format yang benar-benar dikembalikan Rust (`rustFormatVersion`)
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

    fun projectFormatVersion(): VersionCheckResult {
        val loadResult = try {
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
