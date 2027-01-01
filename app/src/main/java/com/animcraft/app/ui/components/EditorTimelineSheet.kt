package com.animcraft.app.ui.components

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.NavigateBefore
import androidx.compose.material.icons.automirrored.filled.NavigateNext
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Remove
import androidx.compose.material.icons.filled.Repeat
import androidx.compose.material.icons.filled.RepeatOne
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.animcraft.app.core.FrameRatePreset
import com.animcraft.app.core.LoopMode
import com.animcraft.app.core.OnionSkinDirection
import com.animcraft.app.core.TimelineController
import com.animcraft.app.core.TimelineState
import com.animcraft.app.core.evaluateOnionSkin

@Composable
internal fun EditorTimelineSheetContent(
    state: TimelineState,
    onStateChange: (TimelineState) -> Unit,
    onStatusMessage: (String) -> Unit
) {
    val activeCel = state.activeCel
    val onionSamples = remember(state.onionSkin, state.currentFrame, state.totalFrames) {
        evaluateOnionSkin(state.onionSkin, state.currentFrame, state.totalFrames)
    }
    val onionByFrame = remember(onionSamples) {
        onionSamples.associateBy { it.frame }
    }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 4.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        // Header & honest disclaimer
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Surface(
                shape = RoundedCornerShape(10.dp),
                color = MaterialTheme.colorScheme.primaryContainer
            ) {
                Box(
                    modifier = Modifier.size(38.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Filled.Movie,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.onPrimaryContainer,
                        modifier = Modifier.size(20.dp)
                    )
                }
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = "Timeline Pratinjau · Tahap 3",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface
                )
                Text(
                    text = "Frame ${state.currentFrame + 1}/${state.totalFrames} · ${state.fpsPreset.label} · ${state.loopMode.label}",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.primary
                )
            }
        }

        Surface(
            shape = RoundedCornerShape(10.dp),
            color = MaterialTheme.colorScheme.surfaceContainerHigh,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
            modifier = Modifier.fillMaxWidth()
        ) {
            Text(
                text = "Pratinjau timing & onion skin lokal — sinkronisasi piksel per-frame ke Rust JNI belum aktif.",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp)
            )
        }

        // Transport controls
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                IconButton(
                    onClick = { onStateChange(TimelineController.stop(state)) },
                    modifier = Modifier.testTag("timeline_stop_button")
                ) {
                    Icon(
                        imageVector = Icons.Filled.Stop,
                        contentDescription = "Berhenti dan kembali ke frame 1"
                    )
                }
                IconButton(
                    onClick = { onStateChange(TimelineController.stepPrev(state)) },
                    modifier = Modifier.testTag("timeline_prev_button")
                ) {
                    Icon(
                        imageVector = Icons.AutoMirrored.Filled.NavigateBefore,
                        contentDescription = "Frame sebelumnya"
                    )
                }
                FilledTonalIconButton(
                    onClick = { onStateChange(TimelineController.togglePlay(state)) },
                    modifier = Modifier.testTag("timeline_play_button")
                ) {
                    Icon(
                        imageVector = if (state.isPlaying) Icons.Filled.Pause else Icons.Filled.PlayArrow,
                        contentDescription = if (state.isPlaying) "Jeda pratinjau" else "Putar pratinjau"
                    )
                }
                IconButton(
                    onClick = { onStateChange(TimelineController.stepNext(state)) },
                    modifier = Modifier.testTag("timeline_next_button")
                ) {
                    Icon(
                        imageVector = Icons.AutoMirrored.Filled.NavigateNext,
                        contentDescription = "Frame berikutnya"
                    )
                }
            }

            IconButton(
                onClick = { onStateChange(TimelineController.toggleLoopMode(state)) },
                modifier = Modifier.testTag("timeline_loop_button")
            ) {
                Icon(
                    imageVector = if (state.loopMode == LoopMode.LOOP) {
                        Icons.Filled.Repeat
                    } else {
                        Icons.Filled.RepeatOne
                    },
                    contentDescription = "Mode putar: ${state.loopMode.label}",
                    tint = if (state.loopMode == LoopMode.LOOP) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    }
                )
            }
        }

        // FPS selector chips
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(
                text = "FPS",
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            FrameRatePreset.entries.forEach { preset ->
                FilterChip(
                    selected = state.fpsPreset == preset,
                    onClick = { onStateChange(TimelineController.setFps(state, preset)) },
                    label = { Text(preset.label) },
                    modifier = Modifier.testTag("timeline_fps_${preset.fps}")
                )
            }
        }

        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

        // Exposure frame strip
        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = "Exposure Sheet",
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface
                )
                Text(
                    text = activeCel?.let {
                        "${it.label} (${it.range.durationFrames} fr)"
                    } ?: "Frame kosong",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(6.dp)
            ) {
                for (frameIndex in 0 until state.totalFrames) {
                    val cel = state.cels.firstOrNull { it.range.contains(frameIndex) }
                    val isCurrent = frameIndex == state.currentFrame
                    val onion = onionByFrame[frameIndex]
                    val isCelStart = cel?.range?.startFrame == frameIndex

                    val containerColor = when {
                        isCurrent -> MaterialTheme.colorScheme.primaryContainer
                        cel != null -> MaterialTheme.colorScheme.secondaryContainer
                        onion?.direction == OnionSkinDirection.PREVIOUS ->
                            MaterialTheme.colorScheme.errorContainer.copy(alpha = 0.55f)
                        onion?.direction == OnionSkinDirection.NEXT ->
                            MaterialTheme.colorScheme.tertiaryContainer.copy(alpha = 0.55f)
                        else -> MaterialTheme.colorScheme.surfaceContainerLow
                    }
                    val borderColor = when {
                        isCurrent -> MaterialTheme.colorScheme.primary
                        onion != null -> MaterialTheme.colorScheme.tertiary
                        cel != null -> MaterialTheme.colorScheme.secondary
                        else -> MaterialTheme.colorScheme.outlineVariant
                    }

                    Surface(
                        onClick = { onStateChange(TimelineController.seek(state, frameIndex)) },
                        shape = RoundedCornerShape(10.dp),
                        color = containerColor,
                        border = BorderStroke(if (isCurrent) 2.dp else 1.dp, borderColor),
                        modifier = Modifier
                            .widthIn(min = 48.dp)
                            .heightIn(min = 56.dp)
                            .testTag("timeline_frame_$frameIndex")
                    ) {
                        Column(
                            modifier = Modifier.padding(horizontal = 8.dp, vertical = 6.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.SpaceBetween
                        ) {
                            Text(
                                text = "${frameIndex + 1}",
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = if (isCurrent) FontWeight.Bold else FontWeight.Medium,
                                color = if (isCurrent) {
                                    MaterialTheme.colorScheme.onPrimaryContainer
                                } else {
                                    MaterialTheme.colorScheme.onSurface
                                }
                            )
                            Text(
                                text = when {
                                    isCelStart -> "●"
                                    cel != null -> "—"
                                    onion != null -> if (onion.direction == OnionSkinDirection.PREVIOUS) "‹" else "›"
                                    else -> "·"
                                },
                                style = MaterialTheme.typography.labelMedium,
                                color = if (isCurrent) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                }
                            )
                        }
                    }
                }
            }

            // Cel actions
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                if (activeCel == null) {
                    OutlinedButton(
                        onClick = {
                            val updated = TimelineController.addCelAt(state, state.currentFrame)
                            if (updated != null) {
                                onStateChange(updated)
                                onStatusMessage("Cel ditambahkan pada frame ${state.currentFrame + 1}")
                            } else {
                                onStatusMessage("Cel tidak dapat ditambahkan di frame ini")
                            }
                        },
                        modifier = Modifier
                            .weight(1f)
                            .testTag("timeline_add_cel_button")
                    ) {
                        Icon(
                            imageVector = Icons.Filled.Add,
                            contentDescription = null,
                            modifier = Modifier.size(18.dp)
                        )
                        Spacer(modifier = Modifier.size(6.dp))
                        Text(
                            text = "Tambah Cel",
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                } else {
                    OutlinedButton(
                        onClick = {
                            val updated = TimelineController.resizeCelDuration(state, activeCel.id, -1)
                            if (updated != null) {
                                onStateChange(updated)
                            } else {
                                onStatusMessage("Durasi minimum cel adalah 1 frame")
                            }
                        },
                        enabled = activeCel.range.durationFrames > 1,
                        modifier = Modifier.testTag("timeline_shrink_cel_button")
                    ) {
                        Icon(
                            imageVector = Icons.Filled.Remove,
                            contentDescription = "Kurangi durasi cel",
                            modifier = Modifier.size(18.dp)
                        )
                    }
                    OutlinedButton(
                        onClick = {
                            val updated = TimelineController.resizeCelDuration(state, activeCel.id, 1)
                            if (updated != null) {
                                onStateChange(updated)
                            } else {
                                onStatusMessage("Tidak ada ruang kosong di kanan cel")
                            }
                        },
                        modifier = Modifier.testTag("timeline_extend_cel_button")
                    ) {
                        Icon(
                            imageVector = Icons.Filled.Add,
                            contentDescription = "Perpanjang durasi cel",
                            modifier = Modifier.size(18.dp)
                        )
                    }
                    Spacer(modifier = Modifier.weight(1f))
                    IconButton(
                        onClick = {
                            val updated = TimelineController.removeCelAt(state, state.currentFrame)
                            if (updated != null) {
                                onStateChange(updated)
                                onStatusMessage("${activeCel.label} dihapus dari timeline")
                            }
                        },
                        modifier = Modifier.testTag("timeline_remove_cel_button")
                    ) {
                        Icon(
                            imageVector = Icons.Filled.Delete,
                            contentDescription = "Hapus cel aktif",
                            tint = MaterialTheme.colorScheme.error
                        )
                    }
                }
            }
        }

        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

        // Onion Skin configuration
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Onion Skin (Pratinjau)",
                        style = MaterialTheme.typography.labelLarge,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Text(
                        text = if (state.onionSkin.enabled && onionSamples.isNotEmpty()) {
                            "Aktif pada frame: ${onionSamples.joinToString { "${it.frame + 1}" }}"
                        } else if (state.onionSkin.enabled) {
                            "Aktif, tidak ada frame tetangga pada batas ini"
                        } else {
                            "Nonaktif"
                        },
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                Switch(
                    checked = state.onionSkin.enabled,
                    onCheckedChange = { onStateChange(TimelineController.toggleOnionSkin(state)) },
                    modifier = Modifier.testTag("timeline_onion_switch")
                )
            }

            if (state.onionSkin.enabled) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    OnionStepper(
                        label = "Sebelum",
                        value = state.onionSkin.prevFrames,
                        minusTag = "timeline_onion_prev_minus",
                        plusTag = "timeline_onion_prev_plus",
                        onMinus = {
                            onStateChange(
                                TimelineController.setOnionSkinPrev(state, state.onionSkin.prevFrames - 1)
                            )
                        },
                        onPlus = {
                            onStateChange(
                                TimelineController.setOnionSkinPrev(state, state.onionSkin.prevFrames + 1)
                            )
                        },
                        modifier = Modifier.weight(1f)
                    )
                    OnionStepper(
                        label = "Sesudah",
                        value = state.onionSkin.nextFrames,
                        minusTag = "timeline_onion_next_minus",
                        plusTag = "timeline_onion_next_plus",
                        onMinus = {
                            onStateChange(
                                TimelineController.setOnionSkinNext(state, state.onionSkin.nextFrames - 1)
                            )
                        },
                        onPlus = {
                            onStateChange(
                                TimelineController.setOnionSkinNext(state, state.onionSkin.nextFrames + 1)
                            )
                        },
                        modifier = Modifier.weight(1f)
                    )
                }
            }
        }

        Spacer(modifier = Modifier.height(8.dp))
    }
}

@Composable
private fun OnionStepper(
    label: String,
    value: Int,
    minusTag: String,
    plusTag: String,
    onMinus: () -> Unit,
    onPlus: () -> Unit,
    modifier: Modifier = Modifier
) {
    Surface(
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        modifier = modifier
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp, vertical = 2.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            IconButton(
                onClick = onMinus,
                enabled = value > 0,
                modifier = Modifier.testTag(minusTag)
            ) {
                Icon(
                    imageVector = Icons.Filled.Remove,
                    contentDescription = "Kurangi onion skin $label",
                    modifier = Modifier.size(18.dp)
                )
            }
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = "$value",
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onSurface
                )
                Text(
                    text = label,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            IconButton(
                onClick = onPlus,
                enabled = value < TimelineController.MAX_ONION_FRAMES,
                modifier = Modifier.testTag(plusTag)
            ) {
                Icon(
                    imageVector = Icons.Filled.Add,
                    contentDescription = "Tambah onion skin $label",
                    modifier = Modifier.size(18.dp)
                )
            }
        }
    }
}
