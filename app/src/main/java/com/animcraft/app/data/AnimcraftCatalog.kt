package com.animcraft.app.data

/** Satu tahap resmi pada `ROADMAP.md` Animcraft. */
data class RoadmapStage(
    val number: Int,
    val name: String,
    val criteria: String,
    val isActive: Boolean = false
)

/** Satu target ABI Android dari `docs/android-native-bridge.md`. */
data class AbiTargetSpec(
    val androidAbi: String,
    val rustTarget: String,
    val linker: String,
    val minApi: Int = 21
)

/** Data statis resmi dari dokumentasi repository Animcraft. */
object AnimcraftCatalog {

    val roadmapStages: List<RoadmapStage> = listOf(
        RoadmapStage(
            number = 0,
            name = "Fondasi proyek dan integrasi Android",
            criteria = "Struktur repo, workspace Rust, kerangka Android, CI dasar, dan dokumentasi build tervalidasi",
            isActive = true
        ),
        RoadmapStage(
            number = 1,
            name = "Abstraksi GPU dan renderer 2D",
            criteria = "Inisialisasi GPU, surface Android, pipeline 2D, dan uji render dasar"
        ),
        RoadmapStage(
            number = 2,
            name = "Gambar raster dan sistem layer",
            criteria = "Kanvas raster, brush dasar, layer, undo/redo"
        ),
        RoadmapStage(
            number = 3,
            name = "Timeline dan frame-by-frame",
            criteria = "Timeline, frame, exposure sheet, onion skin"
        ),
        RoadmapStage(
            number = 4,
            name = "Keyframe dan tween",
            criteria = "Keyframe, interpolasi, easing, playback"
        ),
        RoadmapStage(
            number = 5,
            name = "Renderer vektor",
            criteria = "Path, stroke, fill, transformasi"
        ),
        RoadmapStage(
            number = 6,
            name = "Bone rigging dan IK",
            criteria = "Skeleton 2D, parent bone, inverse kinematics"
        ),
        RoadmapStage(
            number = 7,
            name = "Deformasi mesh",
            criteria = "Mesh karakter, weight, deformasi"
        ),
        RoadmapStage(
            number = 8,
            name = "Renderer 3D",
            criteria = "Import glTF/GLB, mesh, material, depth"
        ),
        RoadmapStage(
            number = 9,
            name = "Kamera dan lingkungan 3D",
            criteria = "Kamera, transformasi scene, pencahayaan pendukung"
        ),
        RoadmapStage(
            number = 10,
            name = "Kompositor hybrid",
            criteria = "Penggabungan layer 2D dan scene 3D"
        ),
        RoadmapStage(
            number = 11,
            name = "Efek visual",
            criteria = "Efek 2D dan compositing nodes"
        ),
        RoadmapStage(
            number = 12,
            name = "Audio dan lip-sync",
            criteria = "Audio timeline, waveform, sinkronisasi mulut"
        ),
        RoadmapStage(
            number = 13,
            name = "Ekspor video",
            criteria = "Render frame, encoding Android, ekspor video"
        ),
        RoadmapStage(
            number = 14,
            name = "UI editor lengkap",
            criteria = "Workspace editor, panel, tool, timeline, manajemen aset"
        ),
        RoadmapStage(
            number = 15,
            name = "Optimasi dan stabilisasi",
            criteria = "Kinerja, kompatibilitas perangkat, crash testing, rilis"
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
        "Binding hanya menyediakan pemeriksaan versi format proyek.",
        "Workflow CI menguji cross-compilation dan keberadaan file .so, bukan pemasangan atau pemanggilan JNI di perangkat Android.",
        "Verifikasi pemanggilan Kotlin ↔ Rust pada perangkat/emulator masih diperlukan.",
        "Build host dan unit test tidak membuktikan library sudah berjalan di Android."
    )

    val hostCheckCommands: List<String> = listOf(
        "cargo fmt --all -- --check",
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo test --workspace --all-targets"
    )
}
