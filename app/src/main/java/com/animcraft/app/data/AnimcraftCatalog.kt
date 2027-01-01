package com.animcraft.app.data

/** Status faktual satu tahap pada `ROADMAP.md` Animcraft. */
enum class StageStatus {
    COMPLETED,
    VERIFICATION_PENDING,
    PLANNED
}

/** Satu tahap resmi pada `ROADMAP.md` Animcraft. */
data class RoadmapStage(
    val number: Int,
    val name: String,
    val criteria: String,
    val status: StageStatus = StageStatus.PLANNED
) {
    /** Tahap yang sudah selesai atau sedang menunggu verifikasi perangkat. */
    val isActive: Boolean
        get() = status != StageStatus.PLANNED
}

/** Satu target ABI Android dari `docs/android-native-bridge.md`. */
data class AbiTargetSpec(
    val androidAbi: String,
    val rustTarget: String,
    val linker: String,
    val minApi: Int = 21
)

/** Data statis resmi yang disinkronkan dengan `ROADMAP.md` dan `docs/AI_HANDOFF.md`. */
object AnimcraftCatalog {

    val roadmapStages: List<RoadmapStage> = listOf(
        RoadmapStage(
            number = 0,
            name = "Fondasi proyek dan integrasi Android",
            criteria = "Struktur repo, workspace Rust, kerangka Android, CI dasar, dan dokumentasi build tervalidasi",
            status = StageStatus.COMPLETED
        ),
        RoadmapStage(
            number = 1,
            name = "Abstraksi GPU dan renderer 2D",
            criteria = "GLES2 aktif saat ini; renderer interface disiapkan agar Skia dapat menjadi backend utama setelah prototype ARM64/ARM32, surface lifecycle, visual/performance parity, packaging, dan uji perangkat lulus",
            status = StageStatus.COMPLETED
        ),
        RoadmapStage(
            number = 2,
            name = "Gambar raster dan sistem layer",
            criteria = "Kanvas raster, brush dasar, layer, undo/redo (menunggu verifikasi perangkat APK terbaru)",
            status = StageStatus.VERIFICATION_PENDING
        ),
        RoadmapStage(
            number = 3,
            name = "Timeline dan frame-by-frame",
            criteria = "Timeline, frame, exposure sheet, onion skin (model inti Rust & pratinjau Kotlin tersedia; JNI per-frame belum terhubung)"
        ),
        RoadmapStage(
            number = 4,
            name = "Keyframe dan tween",
            criteria = "Keyframe, interpolasi, easing, playback; model inti Rust & track skalar Kotlin tersedia (belum terhubung ke UI/JNI)"
        ),
        RoadmapStage(
            number = 5,
            name = "Renderer vektor dan SVG animation",
            criteria = "Path, stroke, fill, transformasi, impor SVG editable, dan laporan kompatibilitas (model inti Rust tersedia; importer/renderer belum terhubung)"
        ),
        RoadmapStage(
            number = 6,
            name = "Bone rigging dan IK",
            criteria = "Skeleton 2D, parent bone, inverse kinematics (model inti Rust tersedia; belum terhubung ke UI/JNI)"
        ),
        RoadmapStage(
            number = 7,
            name = "Deformasi mesh",
            criteria = "Mesh karakter, weight, deformasi LBS (model inti Rust tersedia; belum terhubung ke UI/JNI)"
        ),
        RoadmapStage(
            number = 8,
            name = "Renderer 3D",
            criteria = "Header GLB, mesh, material, depth (model inti Rust tersedia; renderer GPU 3D belum terhubung)"
        ),
        RoadmapStage(
            number = 9,
            name = "Kamera dan lingkungan 3D",
            criteria = "Kamera, transformasi scene, pencahayaan pendukung (model inti Rust tersedia; belum terhubung ke UI/JNI)"
        ),
        RoadmapStage(
            number = 10,
            name = "Kompositor hybrid",
            criteria = "Penggabungan layer 2D dan scene 3D (model inti Rust tersedia; belum terhubung ke pipeline GPU)"
        ),
        RoadmapStage(
            number = 11,
            name = "Efek visual",
            criteria = "Efek 2D dan compositing nodes DAG (model inti Rust tersedia; belum terhubung ke UI/JNI)"
        ),
        RoadmapStage(
            number = 12,
            name = "Audio dan lip-sync",
            criteria = "Audio timeline, waveform, viseme/lip-sync (model inti Rust tersedia; decode audio Android belum terhubung)"
        ),
        RoadmapStage(
            number = 13,
            name = "Ekspor video",
            criteria = "State machine sesi ekspor tersedia di animcraft-media; integrasi FFmpeg & muxing belum dimulai"
        ),
        RoadmapStage(
            number = 14,
            name = "JavaScript runtime dan extension API",
            criteria = "Kontrak manifest/capability tersedia di animcraft-core; engine QuickJS-NG/Boa belum dipilih atau dipasang"
        ),
        RoadmapStage(
            number = 15,
            name = "UI editor lengkap",
            criteria = "Workspace editor, panel, tool, timeline, manajemen aset, serta UI extension yang dirender Kotlin"
        ),
        RoadmapStage(
            number = 16,
            name = "Optimasi dan stabilisasi",
            criteria = "Kinerja, kompatibilitas perangkat, crash testing, keamanan plugin, rilis"
        )
    )

    val definitionOfDone: List<String> = listOf(
        "Implementasi sesuai ruang lingkup tahap.",
        "Pengujian otomatis yang relevan.",
        "Pemeriksaan GitHub Actions yang berhasil.",
        "Catatan keterbatasan dan keputusan teknis.",
        "Verifikasi manual pada Android ketika tahap menyentuh perangkat atau GPU."
    )

    val abiTargets: List<AbiTargetSpec> = listOf(
        AbiTargetSpec(
            androidAbi = "arm64-v8a",
            rustTarget = "aarch64-linux-android",
            linker = "aarch64-linux-android21-clang",
            minApi = 21
        ),
        AbiTargetSpec(
            androidAbi = "armeabi-v7a",
            rustTarget = "armv7-linux-androideabi",
            linker = "armv7a-linux-androideabi21-clang",
            minApi = 21
        )
    )

    val bridgeLimitations: List<String> = listOf(
        "Binding native mencakup 21 simbol: 1 inti (Tahap 0), 7 GLES2 (Tahap 1), dan 13 raster/layer (Tahap 2).",
        "GLES2 adalah renderer aktif saat ini; Skia, FFmpeg, runtime JavaScript, dan penyimpanan persisten belum terintegrasi.",
        "Timeline Pratinjau di Editor berjalan lokal di Kotlin (timing 12/24/30 fps, exposure cel, onion skin); sinkronisasi piksel per-frame ke Rust JNI belum aktif.",
        "Modul inti pure-std Rust untuk Tahap 3–14 sudah ditulis, namun belum dihubungkan ke JNI/UI maupun dinyatakan selesai sebelum lulus CI dan uji perangkat.",
        "Pemulihan EGL context loss alami dan checklist perangkat Tahap 2 masih memerlukan pengujian pada perangkat fisik."
    )

    val hostCheckCommands: List<String> = listOf(
        "cargo fmt --all -- --check",
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo test --workspace --all-targets"
    )
}
