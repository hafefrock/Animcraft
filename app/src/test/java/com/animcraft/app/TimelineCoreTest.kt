package com.animcraft.app

import com.animcraft.app.core.ExposureRange
import com.animcraft.app.core.FrameRatePreset
import com.animcraft.app.core.KeyframeEasing
import com.animcraft.app.core.LoopMode
import com.animcraft.app.core.OnionSkinConfig
import com.animcraft.app.core.OnionSkinDirection
import com.animcraft.app.core.ScalarKeyframe
import com.animcraft.app.core.ScalarKeyframeTrack
import com.animcraft.app.core.TimelineController
import com.animcraft.app.core.evaluateOnionSkin
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TimelineCoreTest {

    @Test
    fun exposure_range_mendeteksi_tumpang_tindih_dan_rentang() {
        val a = ExposureRange(0, 3)
        val b = ExposureRange(3, 2)
        val c = ExposureRange(2, 2)

        assertTrue(a.contains(0))
        assertTrue(a.contains(2))
        assertFalse(a.contains(3))
        assertFalse(a.overlaps(b))
        assertTrue(a.overlaps(c))
        assertNull(ExposureRange.create(-1, 2))
        assertNull(ExposureRange.create(0, 0))
    }

    @Test
    fun tambah_pindah_ubah_durasi_dan_hapus_cel_menjaga_invarian_tanpa_overlap() {
        val initial = TimelineController.defaultState() // Cel 1 pada frame 0..1
        assertNull(TimelineController.addCelAt(initial, 1)) // overlap dengan Cel 1

        val added = TimelineController.addCelAt(initial, 4, durationFrames = 2)
        assertNotNull(added)
        assertEquals(2, added!!.cels.size)
        assertEquals(4, added.cels[1].range.startFrame)

        // Tidak boleh memindah Cel 2 ke frame yang bertabrakan dengan Cel 1
        val cel2Id = added.cels[1].id
        assertNull(TimelineController.moveCel(added, cel2Id, 1))

        val moved = TimelineController.moveCel(added, cel2Id, 6)
        assertNotNull(moved)
        assertEquals(6, TimelineController.celAt(moved!!, 7)?.range?.startFrame)

        // Perpanjang durasi dalam batas totalFrames
        val resized = TimelineController.resizeCelDuration(moved, cel2Id, 2)
        assertNotNull(resized)
        assertEquals(4, resized!!.cels[1].range.durationFrames)
        assertNull(TimelineController.resizeCelDuration(resized, cel2Id, 10))

        // Hapus cel
        val removed = TimelineController.removeCelAt(resized, 6)
        assertNotNull(removed)
        assertEquals(1, removed!!.cels.size)
        assertNull(TimelineController.removeCelAt(removed, 6))
    }

    @Test
    fun playback_mode_loop_dan_once_berjalan_deterministik() {
        var loopState = TimelineController.defaultState().copy(
            totalFrames = 4,
            currentFrame = 3,
            loopMode = LoopMode.LOOP,
            isPlaying = true
        )
        loopState = TimelineController.stepNext(loopState)
        assertEquals(0, loopState.currentFrame)
        assertTrue(loopState.isPlaying)

        loopState = TimelineController.stepPrev(loopState)
        assertEquals(3, loopState.currentFrame)

        var onceState = TimelineController.defaultState().copy(
            totalFrames = 4,
            currentFrame = 3,
            loopMode = LoopMode.ONCE,
            isPlaying = true
        )
        onceState = TimelineController.stepNext(onceState)
        assertEquals(3, onceState.currentFrame)
        assertFalse(onceState.isPlaying)

        // Menekan play lagi di akhir frame mode ONCE mengulang dari frame 0
        val restarted = TimelineController.togglePlay(onceState)
        assertTrue(restarted.isPlaying)
        assertEquals(0, restarted.currentFrame)

        val stopped = TimelineController.stop(restarted)
        assertFalse(stopped.isPlaying)
        assertEquals(0, stopped.currentFrame)
    }

    @Test
    fun preset_fps_menghasilkan_interval_milidetik_yang_benar() {
        assertEquals(83L, FrameRatePreset.FPS_12.frameDurationMs)
        assertEquals(41L, FrameRatePreset.FPS_24.frameDurationMs)
        assertEquals(33L, FrameRatePreset.FPS_30.frameDurationMs)
    }

    @Test
    fun onion_skin_menjepit_batas_dan_menurunkan_opasitas_sesuai_jarak() {
        val disabled = evaluateOnionSkin(OnionSkinConfig(enabled = false), 5, 12)
        assertTrue(disabled.isEmpty())

        val config = OnionSkinConfig(enabled = true, prevFrames = 2, nextFrames = 2, baseOpacity = 150)
        val atStart = evaluateOnionSkin(config, currentFrame = 0, totalFrames = 12)
        assertEquals(listOf(1, 2), atStart.map { it.frame })
        assertTrue(atStart.all { it.direction == OnionSkinDirection.NEXT })
        assertTrue(atStart[0].opacity > atStart[1].opacity)

        val middle = evaluateOnionSkin(config, currentFrame = 5, totalFrames = 12)
        assertEquals(listOf(3, 4, 6, 7), middle.map { it.frame })
        assertEquals(OnionSkinDirection.PREVIOUS, middle[0].direction)
        assertEquals(OnionSkinDirection.PREVIOUS, middle[1].direction)
        assertTrue(middle[1].opacity > middle[0].opacity)
        assertEquals(OnionSkinDirection.NEXT, middle[2].direction)
        assertTrue(middle[2].opacity > middle[3].opacity)
    }

    @Test
    fun keyframe_track_menginterpolasi_linear_hold_ease_dan_clamp() {
        val track = ScalarKeyframeTrack(
            name = "opacity",
            keyframes = listOf(
                ScalarKeyframe(frame = 10, value = 100.0, easing = KeyframeEasing.LINEAR),
                ScalarKeyframe(frame = 0, value = 0.0, easing = KeyframeEasing.LINEAR)
            )
        )
        assertEquals(0.0, track.sample(-5.0)!!, 1e-6)
        assertEquals(50.0, track.sample(5.0)!!, 1e-6)
        assertEquals(100.0, track.sample(20.0)!!, 1e-6)

        val holdTrack = ScalarKeyframeTrack(
            name = "step",
            keyframes = listOf(
                ScalarKeyframe(frame = 0, value = 10.0, easing = KeyframeEasing.HOLD),
                ScalarKeyframe(frame = 4, value = 50.0, easing = KeyframeEasing.LINEAR)
            )
        )
        assertEquals(10.0, holdTrack.sample(3.9)!!, 1e-6)
        assertEquals(50.0, holdTrack.sample(4.0)!!, 1e-6)

        val easeIn = KeyframeEasing.EASE_IN.evaluate(0.5)
        val easeOut = KeyframeEasing.EASE_OUT.evaluate(0.5)
        val easeInOut = KeyframeEasing.EASE_IN_OUT.evaluate(0.5)
        assertEquals(0.25, easeIn, 1e-6)
        assertEquals(0.75, easeOut, 1e-6)
        assertEquals(0.5, easeInOut, 1e-6)
    }
}
