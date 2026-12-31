package com.animcraft.app.core

import com.animcraft.app.NativeBridge
import kotlin.math.abs

/**
 * Port Kotlin murni dari crate `animcraft-core` (`crates/animcraft-core/src/lib.rs`).
 */
object AnimcraftCore {
    /** Identitas versi format proyek Animcraft. */
    const val PROJECT_FORMAT_VERSION: Int = 1
}

/** Jenis kesalahan validasi metadata proyek sesuai `animcraft-core`. */
sealed class ProjectValidationError(val message: String) {
    data object EmptyName : ProjectValidationError("Nama proyek tidak boleh kosong")
    data object ZeroFrameRate : ProjectValidationError("Frame rate harus lebih besar dari nol")
    data object ZeroCanvasSize : ProjectValidationError("Ukuran kanvas harus lebih besar dari nol")
}

/** Hasil validasi pembuatan [ProjectInfo]. */
sealed interface ProjectValidationResult {
    data class Valid(val info: ProjectInfo) : ProjectValidationResult
    data class Invalid(val error: ProjectValidationError) : ProjectValidationResult
}

/** Informasi dasar proyek animasi. */
data class ProjectInfo(
    val name: String,
    val framesPerSecond: Int,
    val width: Int,
    val height: Int
) {
    /** Durasi satu frame dalam milidetik. */
    val frameDurationMs: Double
        get() = 1000.0 / framesPerSecond.toDouble()

    /** Rasio aspek sederhana berdasarkan FPB lebar dan tinggi kanvas. */
    val aspectRatioLabel: String
        get() {
            val divisor = gcd(width, height)
            return "${width / divisor}:${height / divisor}"
        }

    companion object {
        val SAMPLE: ProjectInfo = ProjectInfo(
            name = "Animasi pertama",
            framesPerSecond = 24,
            width = 1920,
            height = 1080
        )

        /** Membuat metadata proyek dan memvalidasi nilai dasarnya. */
        fun create(
            name: String,
            framesPerSecond: Int,
            width: Int,
            height: Int
        ): ProjectValidationResult {
            if (name.trim().isEmpty()) {
                return ProjectValidationResult.Invalid(ProjectValidationError.EmptyName)
            }
            if (framesPerSecond <= 0) {
                return ProjectValidationResult.Invalid(ProjectValidationError.ZeroFrameRate)
            }
            if (width <= 0 || height <= 0) {
                return ProjectValidationResult.Invalid(ProjectValidationError.ZeroCanvasSize)
            }
            return ProjectValidationResult.Valid(
                ProjectInfo(
                    name = name,
                    framesPerSecond = framesPerSecond,
                    width = width,
                    height = height
                )
            )
        }

        private fun gcd(a: Int, b: Int): Int {
            var x = abs(a)
            var y = abs(b)
            while (y != 0) {
                val temp = x % y
                x = y
                y = temp
            }
            return if (x == 0) 1 else x
        }
    }
}

/** Hasil satu kasus uji bawaan repository (`animcraft-core` & `animcraft-android`). */
data class CoreSelfTestResult(
    val id: String,
    val name: String,
    val detail: String,
    val passed: Boolean
)

/** Menjalankan 5 pengujian logika yang sama dengan unit test Rust asli. */
object AnimcraftSelfTestRunner {
    fun runAll(bridge: NativeBridge): List<CoreSelfTestResult> {
        val validResult = ProjectInfo.create("Animasi pertama", 24, 1920, 1080)
        val validPassed = validResult is ProjectValidationResult.Valid &&
            validResult.info.framesPerSecond == 24 &&
            validResult.info.width == 1920 &&
            validResult.info.height == 1080

        val emptyNameResult = ProjectInfo.create("  ", 24, 1920, 1080)
        val emptyNamePassed = emptyNameResult is ProjectValidationResult.Invalid &&
            emptyNameResult.error == ProjectValidationError.EmptyName

        val zeroFpsResult = ProjectInfo.create("Tes", 0, 1920, 1080)
        val zeroFpsPassed = zeroFpsResult is ProjectValidationResult.Invalid &&
            zeroFpsResult.error == ProjectValidationError.ZeroFrameRate

        val zeroCanvasResult = ProjectInfo.create("Tes", 24, 0, 1080)
        val zeroCanvasPassed = zeroCanvasResult is ProjectValidationResult.Invalid &&
            zeroCanvasResult.error == ProjectValidationError.ZeroCanvasSize

        val bridgeVersion = bridge.projectFormatVersion().version
        val bridgePassed = bridgeVersion == AnimcraftCore.PROJECT_FORMAT_VERSION

        return listOf(
            CoreSelfTestResult(
                id = "valid_metadata",
                name = "membuat_metadata_proyek_valid",
                detail = "Animasi pertama · 24 fps · 1920×1080",
                passed = validPassed
            ),
            CoreSelfTestResult(
                id = "reject_empty_name",
                name = "menolak_nama_kosong",
                detail = "Input spasi → \"Nama proyek tidak boleh kosong\"",
                passed = emptyNamePassed
            ),
            CoreSelfTestResult(
                id = "reject_zero_fps",
                name = "menolak_frame_rate_nol",
                detail = "FPS 0 → \"Frame rate harus lebih besar dari nol\"",
                passed = zeroFpsPassed
            ),
            CoreSelfTestResult(
                id = "reject_zero_canvas",
                name = "menolak_kanvas_berukuran_nol",
                detail = "Lebar 0 → \"Ukuran kanvas harus lebih besar dari nol\"",
                passed = zeroCanvasPassed
            ),
            CoreSelfTestResult(
                id = "bridge_version",
                name = "bridge_mengembalikan_versi_format_dari_core",
                detail = "NativeBridge → v$bridgeVersion (harapan v${AnimcraftCore.PROJECT_FORMAT_VERSION})",
                passed = bridgePassed
            )
        )
    }
}
