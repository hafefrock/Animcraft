package com.animcraft.app

import com.animcraft.app.core.AnimcraftCore
import com.animcraft.app.core.AnimcraftSelfTestRunner
import com.animcraft.app.core.ProjectInfo
import com.animcraft.app.core.ProjectValidationError
import com.animcraft.app.core.ProjectValidationResult
import com.animcraft.app.data.AnimcraftCatalog
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AnimcraftCoreTest {

    @Test
    fun membuat_metadata_proyek_valid() {
        val result = ProjectInfo.create("Animasi pertama", 24, 1920, 1080)
        assertTrue(result is ProjectValidationResult.Valid)
        val project = (result as ProjectValidationResult.Valid).info

        assertEquals(24, project.framesPerSecond)
        assertEquals(1920, project.width)
        assertEquals(1080, project.height)
        assertEquals("16:9", project.aspectRatioLabel)
    }

    @Test
    fun menolak_nama_kosong() {
        val result = ProjectInfo.create("  ", 24, 1920, 1080)
        assertEquals(
            ProjectValidationResult.Invalid(ProjectValidationError.EmptyName),
            result
        )
    }

    @Test
    fun menolak_frame_rate_nol() {
        val result = ProjectInfo.create("Tes", 0, 1920, 1080)
        assertEquals(
            ProjectValidationResult.Invalid(ProjectValidationError.ZeroFrameRate),
            result
        )
    }

    @Test
    fun menolak_kanvas_berukuran_nol() {
        val resultWidth = ProjectInfo.create("Tes", 24, 0, 1080)
        val resultHeight = ProjectInfo.create("Tes", 24, 1920, 0)
        assertEquals(
            ProjectValidationResult.Invalid(ProjectValidationError.ZeroCanvasSize),
            resultWidth
        )
        assertEquals(
            ProjectValidationResult.Invalid(ProjectValidationError.ZeroCanvasSize),
            resultHeight
        )
    }

    @Test
    fun bridge_mengembalikan_versi_format_dari_core() {
        val bridge = NativeBridge()
        assertEquals(AnimcraftCore.PROJECT_FORMAT_VERSION, bridge.projectFormatVersion().version)
    }

    @Test
    fun semua_uji_inti_mandiri_lulus() {
        val results = AnimcraftSelfTestRunner.runAll(NativeBridge())
        assertEquals(5, results.size)
        assertTrue(results.all { it.passed })
    }

    @Test
    fun roadmap_berisi_tahap_0_sampai_16_sesuai_status_aktual() {
        val stages = AnimcraftCatalog.roadmapStages
        assertEquals(17, stages.size)
        assertEquals(0, stages.first().number)
        assertEquals(16, stages.last().number)
        assertEquals(com.animcraft.app.data.StageStatus.COMPLETED, stages[0].status)
        assertEquals(com.animcraft.app.data.StageStatus.COMPLETED, stages[1].status)
        assertEquals(com.animcraft.app.data.StageStatus.VERIFICATION_PENDING, stages[2].status)
        assertTrue(stages.drop(3).all { it.status == com.animcraft.app.data.StageStatus.PLANNED })

        val allSymbols = listOf(NativeBridge.JNI_SYMBOL) +
            NativeBridge.RENDERER_JNI_SYMBOLS +
            NativeBridge.RASTER_JNI_SYMBOLS
        assertEquals(21, allSymbols.size)
        assertEquals(21, allSymbols.toSet().size)
    }

    @Test
    fun kontrak_jni_sesuai_dengan_simbol_rust() {
        assertEquals("com.animcraft.app", NativeBridge.PACKAGE_NAME)
        assertEquals("NativeBridge", NativeBridge.CLASS_NAME)
        assertEquals("animcraft_android", NativeBridge.LIBRARY_NAME)
        assertEquals(
            "Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion",
            NativeBridge.JNI_SYMBOL
        )
        // Di JVM host tanpa library Android ARM, native .so tidak dimuat dan tidak boleh crash.
        val result = NativeBridge().projectFormatVersion()
        assertEquals(false, result.isLibraryLoaded)
        assertEquals(false, result.isCallSucceeded)
        assertEquals(null, result.rustFormatVersion)
        assertEquals(NativeBridge.Source.KOTLIN_FALLBACK, result.source)
    }

    @Test
    fun bridge_menangani_unsatisfied_link_error_saat_load_tanpa_crash() {
        val bridge = NativeBridge(
            loadLibraryAction = { throw UnsatisfiedLinkError("no animcraft_android in java.library.path") }
        )
        val result = bridge.projectFormatVersion()

        assertEquals(false, result.isLibraryLoaded)
        assertEquals(false, result.isCallSucceeded)
        assertEquals(null, result.rustFormatVersion)
        assertEquals(AnimcraftCore.PROJECT_FORMAT_VERSION, result.version)
        assertEquals(NativeBridge.Source.KOTLIN_FALLBACK, result.source)
        assertTrue(result.loadError?.contains("UnsatisfiedLinkError") == true)
    }

    @Test
    fun bridge_menangani_unsatisfied_link_error_saat_panggil_metode_jni() {
        val bridge = NativeBridge(
            loadLibraryAction = { NativeBridge.LoadResult(isLoaded = true) },
            invokeNativeVersion = { throw UnsatisfiedLinkError("symbol missing") }
        )
        val result = bridge.projectFormatVersion()

        assertEquals(true, result.isLibraryLoaded)
        assertEquals(false, result.isCallSucceeded)
        assertEquals(null, result.rustFormatVersion)
        assertEquals(NativeBridge.Source.KOTLIN_FALLBACK, result.source)
        assertTrue(result.callError?.contains("UnsatisfiedLinkError") == true)
    }

    @Test
    fun bridge_menangani_exception_saat_panggil_metode_jni() {
        val bridge = NativeBridge(
            loadLibraryAction = { NativeBridge.LoadResult(isLoaded = true) },
            invokeNativeVersion = { throw IllegalStateException("JNI bridge failure") }
        )
        val result = bridge.projectFormatVersion()

        assertEquals(true, result.isLibraryLoaded)
        assertEquals(false, result.isCallSucceeded)
        assertEquals(null, result.rustFormatVersion)
        assertEquals(NativeBridge.Source.KOTLIN_FALLBACK, result.source)
        assertTrue(result.callError?.contains("IllegalStateException") == true)
    }

    @Test
    fun bridge_membedakan_sukses_simulasi_jvm_dari_fallback() {
        // Pengujian logika alur JVM saja (bukan bukti pemanggilan .so Rust di perangkat Android).
        val bridge = NativeBridge(
            loadLibraryAction = { NativeBridge.LoadResult(isLoaded = true) },
            invokeNativeVersion = { 1 }
        )
        val result = bridge.projectFormatVersion()

        assertEquals(true, result.isLibraryLoaded)
        assertEquals(true, result.isCallSucceeded)
        assertEquals(1, result.rustFormatVersion)
        assertEquals(1, result.version)
        assertEquals(NativeBridge.Source.NATIVE_JNI, result.source)
        assertEquals(null, result.loadError)
        assertEquals(null, result.callError)
    }
}
