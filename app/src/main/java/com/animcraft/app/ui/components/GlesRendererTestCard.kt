package com.animcraft.app.ui.components

import android.graphics.PixelFormat
import android.view.SurfaceView
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.ErrorOutline
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material.icons.filled.Videocam
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.animcraft.app.R
import com.animcraft.app.render.AndroidGlesSurfaceHost
import com.animcraft.app.render.RendererVisualTestMode

@Composable
fun GlesRendererTestCard() {
    val lifecycleOwner = LocalLifecycleOwner.current
    val host = remember { AndroidGlesSurfaceHost() }
    val status by host.status.collectAsStateWithLifecycle()
    var surfaceViewRef by remember { mutableStateOf<SurfaceView?>(null) }

    DisposableEffect(lifecycleOwner, host) {
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_PAUSE -> host.onPause()
                Lifecycle.Event.ON_RESUME -> host.onResume()
                else -> Unit
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose {
            lifecycleOwner.lifecycle.removeObserver(observer)
            surfaceViewRef?.holder?.removeCallback(host.surfaceCallback)
            surfaceViewRef = null
            host.release()
        }
    }

    Card(
        modifier = Modifier
            .fillMaxWidth()
            .testTag("gles_renderer_test_card"),
        shape = MaterialTheme.shapes.large,
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surfaceContainer
        ),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant)
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(40.dp)
                        .background(
                            color = MaterialTheme.colorScheme.primaryContainer,
                            shape = MaterialTheme.shapes.small
                        ),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Filled.Videocam,
                        contentDescription = null,
                        tint = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.size(22.dp)
                    )
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = stringResource(R.string.gles_test_title),
                        style = MaterialTheme.typography.titleLarge,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Text(
                        text = stringResource(R.string.gles_test_subtitle),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(220.dp)
                    .clip(MaterialTheme.shapes.medium)
                    .background(MaterialTheme.colorScheme.surfaceContainerLowest)
                    .border(
                        width = 1.dp,
                        color = if (status.isPresenterReady) {
                            MaterialTheme.colorScheme.tertiary.copy(alpha = 0.6f)
                        } else {
                            MaterialTheme.colorScheme.outline
                        },
                        shape = MaterialTheme.shapes.medium
                    )
            ) {
                AndroidView(
                    factory = { context ->
                        SurfaceView(context).apply {
                            holder.setFormat(PixelFormat.RGBA_8888)
                            holder.addCallback(host.surfaceCallback)
                            surfaceViewRef = this
                        }
                    },
                    onRelease = { view ->
                        view.holder.removeCallback(host.surfaceCallback)
                        if (surfaceViewRef === view) {
                            surfaceViewRef = null
                        }
                    },
                    modifier = Modifier
                        .fillMaxSize()
                        .testTag("gles_surface_view")
                )
            }

            LazyRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                item {
                    ModeFilterChip(
                        label = stringResource(R.string.gles_mode_clear),
                        selected = status.selectedMode == RendererVisualTestMode.CLEAR_FRAME,
                        onClick = { host.selectMode(RendererVisualTestMode.CLEAR_FRAME) },
                        testTag = "gles_mode_clear_chip"
                    )
                }
                item {
                    ModeFilterChip(
                        label = stringResource(R.string.gles_mode_rect),
                        selected = status.selectedMode == RendererVisualTestMode.COLORED_RECT,
                        onClick = { host.selectMode(RendererVisualTestMode.COLORED_RECT) },
                        testTag = "gles_mode_rect_chip"
                    )
                }
                item {
                    ModeFilterChip(
                        label = stringResource(R.string.gles_mode_batch),
                        selected = status.selectedMode == RendererVisualTestMode.INDEXED_BATCH,
                        onClick = { host.selectMode(RendererVisualTestMode.INDEXED_BATCH) },
                        testTag = "gles_mode_batch_chip"
                    )
                }
                item {
                    ModeFilterChip(
                        label = stringResource(R.string.gles_mode_texture),
                        selected = status.selectedMode == RendererVisualTestMode.RGBA8_TEXTURE,
                        onClick = { host.selectMode(RendererVisualTestMode.RGBA8_TEXTURE) },
                        testTag = "gles_mode_texture_chip"
                    )
                }
            }

            Surface(
                color = MaterialTheme.colorScheme.surfaceContainerLow,
                shape = MaterialTheme.shapes.medium,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("gles_status_panel")
            ) {
                Column(
                    modifier = Modifier.padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    val frameTint = when (status.lastFrameSucceeded) {
                        true -> MaterialTheme.colorScheme.tertiary
                        false -> MaterialTheme.colorScheme.error
                        null -> MaterialTheme.colorScheme.secondary
                    }
                    val frameIcon = when (status.lastFrameSucceeded) {
                        true -> Icons.Filled.CheckCircle
                        false -> Icons.Filled.ErrorOutline
                        null -> Icons.Filled.Schedule
                    }
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        Icon(
                            imageVector = frameIcon,
                            contentDescription = status.statusMessage,
                            tint = frameTint,
                            modifier = Modifier.size(18.dp)
                        )
                        Text(
                            text = status.statusMessage,
                            style = MaterialTheme.typography.labelMedium,
                            color = frameTint
                        )
                    }

                    HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

                    RendererDiagRow(
                        label = stringResource(R.string.gles_diag_thread),
                        value = status.ownerThreadName ?: "-"
                    )
                    RendererDiagRow(
                        label = stringResource(R.string.gles_diag_surface),
                        value = if (status.isSurfaceAvailable) {
                            "${status.surfaceWidth} × ${status.surfaceHeight} px"
                        } else {
                            stringResource(R.string.gles_diag_unavailable)
                        }
                    )
                    RendererDiagRow(
                        label = stringResource(R.string.gles_diag_presenter),
                        value = when {
                            status.isPaused -> stringResource(R.string.gles_diag_paused)
                            status.isPresenterReady -> stringResource(R.string.gles_diag_ready)
                            else -> stringResource(R.string.gles_diag_not_created)
                        }
                    )
                    RendererDiagRow(
                        label = stringResource(R.string.gles_diag_lifecycle_counts),
                        value = "recreate: ${status.recreateCount} · context recovery: ${status.contextLossRecoveries}"
                    )

                    if (!status.lastError.isNullOrBlank()) {
                        Surface(
                            color = MaterialTheme.colorScheme.errorContainer,
                            shape = RoundedCornerShape(8.dp),
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(
                                text = status.lastError ?: "",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                                modifier = Modifier.padding(10.dp)
                            )
                        }
                    }
                }
            }

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Button(
                    onClick = { host.requestRender() },
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MaterialTheme.colorScheme.primary,
                        contentColor = MaterialTheme.colorScheme.onPrimary
                    ),
                    modifier = Modifier
                        .weight(1f)
                        .height(48.dp)
                        .testTag("gles_render_again_button")
                ) {
                    Icon(
                        imageVector = Icons.Filled.PlayArrow,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp)
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = stringResource(R.string.gles_action_render),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }

                OutlinedButton(
                    onClick = { host.recreatePresenter() },
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
                    modifier = Modifier
                        .weight(1.1f)
                        .height(48.dp)
                        .testTag("gles_recreate_presenter_button")
                ) {
                    Icon(
                        imageVector = Icons.Filled.Refresh,
                        contentDescription = null,
                        modifier = Modifier.size(18.dp)
                    )
                    Spacer(modifier = Modifier.width(6.dp))
                    Text(
                        text = stringResource(R.string.gles_action_recreate),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

            RasterDocumentTestControls(host = host)

            Text(
                text = stringResource(R.string.gles_device_verification_note),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun ModeFilterChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    testTag: String
) {
    FilterChip(
        selected = selected,
        onClick = onClick,
        label = { Text(text = label) },
        colors = FilterChipDefaults.filterChipColors(
            selectedContainerColor = MaterialTheme.colorScheme.primaryContainer,
            selectedLabelColor = MaterialTheme.colorScheme.onPrimaryContainer
        ),
        modifier = Modifier.testTag(testTag)
    )
}

@Composable
private fun RendererDiagRow(label: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Text(
            text = value,
            style = MaterialTheme.typography.labelSmall,
            color = MaterialTheme.colorScheme.onSurface
        )
    }
}
