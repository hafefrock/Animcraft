package com.animcraft.app

import com.animcraft.app.core.AnimcraftCore

/**
 * Kontrak batas native Android untuk Animcraft.
 *
 * Mempertahankan nama paket, kelas, dan simbol JNI sesuai dokumen
 * `docs/android-native-bridge.md`:
 * `Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion`.
 *
 * Apabila library `libanimcraft_android.so` tidak dibundel pada APK ini,
 * pemanggilan otomatis beralih ke implementasi inti Kotlin [AnimcraftCore].
 */
class NativeBridge {

    enum class Source {
        NATIVE_JNI,
        KOTLIN_FALLBACK
    }

    data class VersionCheckResult(
        val version: Int,
        val source: Source
    )

    external fun nativeProjectFormatVersion(): Int

    fun projectFormatVersion(): VersionCheckResult {
        return if (isNativeLibraryLoaded) {
            runCatching { nativeProjectFormatVersion() }
                .map { VersionCheckResult(it, Source.NATIVE_JNI) }
                .getOrElse {
                    VersionCheckResult(
                        version = AnimcraftCore.PROJECT_FORMAT_VERSION,
                        source = Source.KOTLIN_FALLBACK
                    )
                }
        } else {
            VersionCheckResult(
                version = AnimcraftCore.PROJECT_FORMAT_VERSION,
                source = Source.KOTLIN_FALLBACK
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

        val isNativeLibraryLoaded: Boolean = try {
            System.loadLibrary(LIBRARY_NAME)
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        } catch (_: SecurityException) {
            false
        }
    }
}
