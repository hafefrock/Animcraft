package com.animcraft.app.render

/**
 * Data pengujian visual awal yang dikirim melalui JNI ke presenter GLES2 Rust.
 * Tidak melakukan simulasi render di sisi Kotlin.
 */
object RendererTestPatterns {

    // Warna clear frame bernuansa biru gelap studio Animcraft.
    val clearColor: FloatArray = floatArrayOf(0.08f, 0.14f, 0.24f, 1.0f)

    // Bounds rectangle ternormalisasi dengan origin kiri atas [0, 1].
    data class RectSpec(
        val x: Float,
        val y: Float,
        val width: Float,
        val height: Float,
        val r: Float,
        val g: Float,
        val b: Float,
        val a: Float
    )

    val coloredRect = RectSpec(
        x = 0.16f,
        y = 0.18f,
        width = 0.68f,
        height = 0.64f,
        r = 0.957f,
        g = 0.482f,
        b = 0.243f,
        a = 0.92f
    )

    /**
     * Batch 2D indexed: 1 quad utama berwarna gradasi + 1 segitiga overlay semi-transparan
     * untuk menguji blending source-over.
     *
     * Format tiap vertex: `x, y, r, g, b, a` (6 float, posisi dalam NDC [-1, 1]).
     */
    val batchVertices: FloatArray = floatArrayOf(
        // Quad utama (kiri-bawah, kanan-bawah, kanan-atas, kiri-atas)
        -0.72f, -0.62f, 0.384f, 0.710f, 0.898f, 1.0f,
        0.72f, -0.62f, 0.957f, 0.482f, 0.243f, 1.0f,
        0.72f, 0.62f, 0.980f, 0.784f, 0.349f, 1.0f,
        -0.72f, 0.62f, 0.478f, 0.851f, 0.639f, 1.0f,
        // Segitiga overlay semi-transparan (alpha 0.65)
        -0.36f, -0.30f, 1.0f, 1.0f, 1.0f, 0.65f,
        0.48f, -0.10f, 0.08f, 0.14f, 0.24f, 0.70f,
        0.0f, 0.46f, 0.957f, 0.482f, 0.243f, 0.72f
    )

    val batchIndices: IntArray = intArrayOf(
        0, 1, 2,
        0, 2, 3,
        4, 5, 6
    )

    const val TEXTURE_WIDTH: Int = 8
    const val TEXTURE_HEIGHT: Int = 8

    // Bounds render tekstur ternormalisasi dengan origin kiri atas [0, 1].
    const val TEXTURE_X: Float = 0.22f
    const val TEXTURE_Y: Float = 0.16f
    const val TEXTURE_DRAW_WIDTH: Float = 0.56f
    const val TEXTURE_DRAW_HEIGHT: Float = 0.68f

    /**
     * Membuat tekstur RGBA8 8×8 tightly packed (baris atas ke bawah).
     * Empat sudut diberi penanda warna solid (kiri-atas merah, kanan-atas hijau,
     * kiri-bawah biru, kanan-bawah amber) agar orientasi UV dan sampling mudah
     * diverifikasi pada layar perangkat Android.
     */
    fun createTestTextureRgba8(): ByteArray {
        val pixels = ByteArray(TEXTURE_WIDTH * TEXTURE_HEIGHT * 4)
        for (y in 0 until TEXTURE_HEIGHT) {
            for (x in 0 until TEXTURE_WIDTH) {
                val offset = (y * TEXTURE_WIDTH + x) * 4
                val isLight = ((x + y) % 2) == 0
                val rgba = when {
                    x < 2 && y < 2 -> intArrayOf(244, 78, 63, 255)    // Kiri-atas: merah
                    x >= TEXTURE_WIDTH - 2 && y < 2 -> intArrayOf(69, 209, 134, 255) // Kanan-atas: hijau
                    x < 2 && y >= TEXTURE_HEIGHT - 2 -> intArrayOf(72, 166, 235, 255) // Kiri-bawah: biru
                    x >= TEXTURE_WIDTH - 2 && y >= TEXTURE_HEIGHT - 2 -> intArrayOf(250, 198, 66, 255) // Kanan-bawah: amber
                    isLight -> intArrayOf(236, 239, 246, 255)
                    else -> intArrayOf(36, 44, 60, 210)
                }
                pixels[offset] = rgba[0].toByte()
                pixels[offset + 1] = rgba[1].toByte()
                pixels[offset + 2] = rgba[2].toByte()
                pixels[offset + 3] = rgba[3].toByte()
            }
        }
        return pixels
    }
}
