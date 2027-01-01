package com.animcraft.app.core

/**
 * Preset laju frame kanonis untuk pratinjau timeline (selaras dengan
 * `RationalRate::FPS_12`, `FPS_24`, dan `FPS_30` di `animcraft-core/src/timeline.rs`).
 */
enum class FrameRatePreset(val fps: Int, val label: String) {
    FPS_12(12, "12 fps"),
    FPS_24(24, "24 fps"),
    FPS_30(30, "30 fps");

    val frameDurationMs: Long
        get() = (1000.0 / fps.toDouble()).toLong().coerceAtLeast(1L)
}

/** Mode pemutaran timeline. */
enum class LoopMode(val label: String) {
    LOOP("Loop"),
    ONCE("Sekali")
}

/** Rentang exposure non-kosong (`startFrame` selama `durationFrames`). */
data class ExposureRange(
    val startFrame: Int,
    val durationFrames: Int
) {
    init {
        require(startFrame >= 0) { "startFrame tidak boleh negatif" }
        require(durationFrames > 0) { "durationFrames harus lebih besar dari nol" }
    }

    val endExclusive: Int
        get() = startFrame + durationFrames

    fun contains(frame: Int): Boolean = frame in startFrame until endExclusive

    fun overlaps(other: ExposureRange): Boolean =
        startFrame < other.endExclusive && other.startFrame < endExclusive

    companion object {
        fun create(startFrame: Int, durationFrames: Int): ExposureRange? {
            if (startFrame < 0 || durationFrames <= 0) return null
            if (startFrame.toLong() + durationFrames.toLong() > Int.MAX_VALUE.toLong()) return null
            return ExposureRange(startFrame, durationFrames)
        }
    }
}

/** Satu cel pada exposure sheet lokal (pratinjau Tahap 3 sebelum sinkronisasi JNI). */
data class TimelineCel(
    val id: Long,
    val range: ExposureRange,
    val label: String
)

/** Konfigurasi onion skin di sekitar frame aktif. */
data class OnionSkinConfig(
    val enabled: Boolean = false,
    val prevFrames: Int = 2,
    val nextFrames: Int = 1,
    val baseOpacity: Int = 140
)

/** Arah relatif sampel onion skin terhadap frame aktif. */
enum class OnionSkinDirection {
    PREVIOUS,
    NEXT
}

/** Satu sampel frame referensi onion skin. */
data class OnionSkinSample(
    val frame: Int,
    val direction: OnionSkinDirection,
    val opacity: Int
)

/**
 * Menghasilkan daftar sampel onion skin secara deterministik di sekitar `currentFrame`.
 * Opasitas menurun linear terhadap jarak dan frame dijepit ke `[0, totalFrames - 1]`.
 */
fun evaluateOnionSkin(
    config: OnionSkinConfig,
    currentFrame: Int,
    totalFrames: Int
): List<OnionSkinSample> {
    if (!config.enabled || config.baseOpacity <= 0 || totalFrames <= 0) {
        return emptyList()
    }
    val safeCurrent = currentFrame.coerceIn(0, totalFrames - 1)
    val safeBase = config.baseOpacity.coerceIn(0, 255)
    val samples = mutableListOf<OnionSkinSample>()

    val prevCount = config.prevFrames.coerceAtLeast(0)
    for (distance in prevCount downTo 1) {
        val target = safeCurrent - distance
        if (target >= 0) {
            val opacity = (safeBase * (prevCount + 1 - distance) / (prevCount + 1)).coerceIn(1, 255)
            samples.add(OnionSkinSample(target, OnionSkinDirection.PREVIOUS, opacity))
        }
    }

    val nextCount = config.nextFrames.coerceAtLeast(0)
    for (distance in 1..nextCount) {
        val target = safeCurrent + distance
        if (target < totalFrames) {
            val opacity = (safeBase * (nextCount + 1 - distance) / (nextCount + 1)).coerceIn(1, 255)
            samples.add(OnionSkinSample(target, OnionSkinDirection.NEXT, opacity))
        }
    }

    return samples
}

/** State imutabel pratinjau timeline lokal di Editor. */
data class TimelineState(
    val totalFrames: Int = 12,
    val currentFrame: Int = 0,
    val fpsPreset: FrameRatePreset = FrameRatePreset.FPS_12,
    val loopMode: LoopMode = LoopMode.LOOP,
    val isPlaying: Boolean = false,
    val cels: List<TimelineCel> = listOf(
        TimelineCel(id = 1L, range = ExposureRange(0, 2), label = "Cel 1")
    ),
    val onionSkin: OnionSkinConfig = OnionSkinConfig(),
    val nextCelId: Long = 2L
) {
    val activeCel: TimelineCel?
        get() = cels.firstOrNull { it.range.contains(currentFrame) }
}

/** Operasi murni dan deterministik untuk [TimelineState]. */
object TimelineController {
    const val MIN_TOTAL_FRAMES: Int = 4
    const val MAX_TOTAL_FRAMES: Int = 48
    const val MAX_ONION_FRAMES: Int = 2

    fun defaultState(): TimelineState = TimelineState()

    fun celAt(state: TimelineState, frame: Int): TimelineCel? =
        state.cels.firstOrNull { it.range.contains(frame) }

    fun addCelAt(
        state: TimelineState,
        frame: Int,
        durationFrames: Int = 1
    ): TimelineState? {
        if (frame !in 0 until state.totalFrames) return null
        val range = ExposureRange.create(frame, durationFrames) ?: return null
        if (range.endExclusive > state.totalFrames) return null
        if (state.cels.any { it.range.overlaps(range) }) return null

        val id = state.nextCelId
        val newCel = TimelineCel(id = id, range = range, label = "Cel $id")
        val sorted = (state.cels + newCel).sortedBy { it.range.startFrame }
        return state.copy(cels = sorted, nextCelId = id + 1L)
    }

    fun removeCelAt(state: TimelineState, frame: Int): TimelineState? {
        val target = celAt(state, frame) ?: return null
        return state.copy(cels = state.cels.filterNot { it.id == target.id })
    }

    fun moveCel(state: TimelineState, celId: Long, newStartFrame: Int): TimelineState? {
        val target = state.cels.firstOrNull { it.id == celId } ?: return null
        val movedRange = ExposureRange.create(newStartFrame, target.range.durationFrames) ?: return null
        if (movedRange.endExclusive > state.totalFrames) return null
        if (state.cels.any { it.id != celId && it.range.overlaps(movedRange) }) return null

        val updated = state.cels
            .map { if (it.id == celId) it.copy(range = movedRange) else it }
            .sortedBy { it.range.startFrame }
        return state.copy(cels = updated)
    }

    fun resizeCelDuration(state: TimelineState, celId: Long, deltaFrames: Int): TimelineState? {
        val target = state.cels.firstOrNull { it.id == celId } ?: return null
        val newDuration = target.range.durationFrames + deltaFrames
        val newRange = ExposureRange.create(target.range.startFrame, newDuration) ?: return null
        if (newRange.endExclusive > state.totalFrames) return null
        if (state.cels.any { it.id != celId && it.range.overlaps(newRange) }) return null

        val updated = state.cels
            .map { if (it.id == celId) it.copy(range = newRange) else it }
        return state.copy(cels = updated)
    }

    fun seek(state: TimelineState, frame: Int): TimelineState =
        state.copy(currentFrame = frame.coerceIn(0, state.totalFrames - 1))

    fun stepNext(state: TimelineState): TimelineState {
        val lastFrame = state.totalFrames - 1
        return if (state.currentFrame < lastFrame) {
            state.copy(currentFrame = state.currentFrame + 1)
        } else if (state.loopMode == LoopMode.LOOP) {
            state.copy(currentFrame = 0)
        } else {
            state.copy(currentFrame = lastFrame, isPlaying = false)
        }
    }

    fun stepPrev(state: TimelineState): TimelineState {
        return if (state.currentFrame > 0) {
            state.copy(currentFrame = state.currentFrame - 1)
        } else if (state.loopMode == LoopMode.LOOP) {
            state.copy(currentFrame = state.totalFrames - 1)
        } else {
            state.copy(currentFrame = 0)
        }
    }

    fun togglePlay(state: TimelineState): TimelineState {
        if (state.isPlaying) {
            return state.copy(isPlaying = false)
        }
        val restartAtZero = state.loopMode == LoopMode.ONCE &&
            state.currentFrame >= state.totalFrames - 1
        return state.copy(
            isPlaying = true,
            currentFrame = if (restartAtZero) 0 else state.currentFrame
        )
    }

    fun stop(state: TimelineState): TimelineState =
        state.copy(isPlaying = false, currentFrame = 0)

    fun setFps(state: TimelineState, preset: FrameRatePreset): TimelineState =
        state.copy(fpsPreset = preset)

    fun toggleLoopMode(state: TimelineState): TimelineState =
        state.copy(loopMode = if (state.loopMode == LoopMode.LOOP) LoopMode.ONCE else LoopMode.LOOP)

    fun setTotalFrames(state: TimelineState, count: Int): TimelineState {
        val clamped = count.coerceIn(MIN_TOTAL_FRAMES, MAX_TOTAL_FRAMES)
        val trimmedCels = state.cels.mapNotNull { cel ->
            if (cel.range.startFrame >= clamped) {
                null
            } else {
                val maxDuration = clamped - cel.range.startFrame
                val newDuration = cel.range.durationFrames.coerceAtMost(maxDuration)
                cel.copy(range = ExposureRange(cel.range.startFrame, newDuration))
            }
        }
        return state.copy(
            totalFrames = clamped,
            currentFrame = state.currentFrame.coerceIn(0, clamped - 1),
            cels = trimmedCels
        )
    }

    fun toggleOnionSkin(state: TimelineState): TimelineState =
        state.copy(onionSkin = state.onionSkin.copy(enabled = !state.onionSkin.enabled))

    fun setOnionSkinPrev(state: TimelineState, count: Int): TimelineState =
        state.copy(onionSkin = state.onionSkin.copy(prevFrames = count.coerceIn(0, MAX_ONION_FRAMES)))

    fun setOnionSkinNext(state: TimelineState, count: Int): TimelineState =
        state.copy(onionSkin = state.onionSkin.copy(nextFrames = count.coerceIn(0, MAX_ONION_FRAMES)))
}

/**
 * Kurva easing dasar selaras dengan `crates/animcraft-core/src/keyframe.rs` (Tahap 4).
 */
enum class KeyframeEasing {
    LINEAR,
    HOLD,
    EASE_IN,
    EASE_OUT,
    EASE_IN_OUT;

    fun evaluate(t: Double): Double {
        val clamped = t.coerceIn(0.0, 1.0)
        return when (this) {
            LINEAR -> clamped
            HOLD -> if (clamped >= 1.0) 1.0 else 0.0
            EASE_IN -> clamped * clamped
            EASE_OUT -> 1.0 - (1.0 - clamped) * (1.0 - clamped)
            EASE_IN_OUT -> if (clamped < 0.5) {
                2.0 * clamped * clamped
            } else {
                val inv = -2.0 * clamped + 2.0
                1.0 - (inv * inv) / 2.0
            }
        }
    }
}

/** Satu keyframe skalar pada track animasi. */
data class ScalarKeyframe(
    val frame: Int,
    val value: Double,
    val easing: KeyframeEasing = KeyframeEasing.LINEAR
)

/** Track animasi skalar terurut berdasarkan frame dengan interpolasi deterministik. */
class ScalarKeyframeTrack(
    val name: String,
    keyframes: List<ScalarKeyframe>
) {
    val keyframes: List<ScalarKeyframe> = keyframes
        .filter { it.frame >= 0 && it.value.isFinite() }
        .associateBy { it.frame }
        .values
        .sortedBy { it.frame }

    fun sample(frame: Double): Double? {
        if (keyframes.isEmpty() || !frame.isFinite()) return null
        if (frame <= keyframes.first().frame) return keyframes.first().value
        if (frame >= keyframes.last().frame) return keyframes.last().value

        for (index in 0 until keyframes.lastIndex) {
            val left = keyframes[index]
            val right = keyframes[index + 1]
            if (frame >= left.frame && frame <= right.frame) {
                val span = (right.frame - left.frame).toDouble()
                if (span <= 0.0) return right.value
                val t = (frame - left.frame) / span
                val eased = left.easing.evaluate(t)
                return left.value + (right.value - left.value) * eased
            }
        }
        return keyframes.last().value
    }
}
