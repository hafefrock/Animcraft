package com.animcraft.app.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.DeveloperBoard
import androidx.compose.material.icons.filled.ErrorOutline
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Memory
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material.icons.filled.Terminal
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import android.content.ClipData
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import com.animcraft.app.NativeBridge
import com.animcraft.app.R
import com.animcraft.app.data.AbiTargetSpec
import com.animcraft.app.data.AnimcraftCatalog
import com.animcraft.app.ui.AnimcraftUiState
import com.animcraft.app.ui.components.GlesRendererTestCard

@Composable
fun BridgeScreen(
    uiState: AnimcraftUiState,
    onCheckVersion: () -> Unit,
    onShowMessage: (String) -> Unit,
    onBack: () -> Unit = {}
) {
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    val copiedMessage = stringResource(R.string.bridge_symbol_copied)

    Column(modifier = Modifier.fillMaxSize()) {
        SubPageHeader(
            title = stringResource(R.string.bridge_title),
            subtitle = stringResource(R.string.bridge_subtitle),
            onBack = onBack,
            backTestTag = "bridge_back_button"
        )

        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .testTag("bridge_screen_list"),
            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {

        item {
            BridgeStatusCard(
                uiState = uiState,
                onCheckVersion = onCheckVersion
            )
        }

        item {
            GlesRendererTestCard()
        }

        item {
            BridgeContractCard(
                onCopySymbol = {
                    scope.launch {
                        clipboard.setClipEntry(
                            ClipEntry(ClipData.newPlainText("JNI symbol", NativeBridge.JNI_SYMBOL))
                        )
                        onShowMessage(copiedMessage)
                    }
                }
            )
        }

        item {
            AbiTargetsCard()
        }

        item {
            BridgeLimitationsCard()
        }

        item {
            HostChecksCard()
        }

        item {
            Spacer(modifier = Modifier.height(8.dp))
        }
        }
    }
}

@Composable
private fun BridgeStatusCard(
    uiState: AnimcraftUiState,
    onCheckVersion: () -> Unit
) {
    val check = uiState.lastBridgeCheck
    val allOk = check.isLibraryLoaded && check.isCallSucceeded && check.rustFormatVersion != null
    val partialFail = check.isLibraryLoaded && !check.isCallSucceeded

    val accent = when {
        allOk -> MaterialTheme.colorScheme.tertiary
        partialFail -> MaterialTheme.colorScheme.error
        else -> MaterialTheme.colorScheme.secondary
    }
    val headlineRes = when {
        allOk -> R.string.bridge_status_native
        partialFail -> R.string.bridge_status_loaded_call_failed
        else -> R.string.bridge_status_kotlin
    }
    val iconContainerColor = when {
        allOk -> MaterialTheme.colorScheme.tertiaryContainer
        partialFail -> MaterialTheme.colorScheme.errorContainer
        else -> MaterialTheme.colorScheme.secondaryContainer
    }

    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surfaceContainer
        ),
        border = BorderStroke(1.dp, accent.copy(alpha = 0.55f))
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .background(
                            color = iconContainerColor,
                            shape = MaterialTheme.shapes.small
                        ),
                    contentAlignment = Alignment.Center
                ) {
                    Icon(
                        imageVector = Icons.Filled.Memory,
                        contentDescription = null,
                        tint = accent,
                        modifier = Modifier.size(24.dp)
                    )
                }
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(2.dp)
                ) {
                    Text(
                        text = stringResource(R.string.bridge_status_heading),
                        style = MaterialTheme.typography.titleMedium,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Text(
                        text = stringResource(headlineRes),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }

            Surface(
                color = MaterialTheme.colorScheme.surfaceContainerLow,
                shape = MaterialTheme.shapes.medium,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("bridge_version_result")
            ) {
                Column(
                    modifier = Modifier.padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp)
                ) {
                    JniDiagnosticRow(
                        label = stringResource(R.string.bridge_diag_load_label),
                        value = stringResource(
                            if (check.isLibraryLoaded) R.string.bridge_diag_load_ok else R.string.bridge_diag_load_fail
                        ),
                        state = if (check.isLibraryLoaded) DiagState.PASS else DiagState.FAIL,
                        detail = check.loadError
                    )
                    HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                    JniDiagnosticRow(
                        label = stringResource(R.string.bridge_diag_call_label),
                        value = stringResource(
                            when {
                                check.isCallSucceeded -> R.string.bridge_diag_call_ok
                                check.isLibraryLoaded -> R.string.bridge_diag_call_fail
                                else -> R.string.bridge_diag_call_skipped
                            }
                        ),
                        state = when {
                            check.isCallSucceeded -> DiagState.PASS
                            check.isLibraryLoaded -> DiagState.FAIL
                            else -> DiagState.PENDING
                        },
                        detail = check.callError
                    )
                    HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                    val rustVersion = check.rustFormatVersion
                    JniDiagnosticRow(
                        label = stringResource(R.string.bridge_diag_rust_version_label),
                        value = if (rustVersion != null) {
                            stringResource(R.string.bridge_diag_rust_version_ok, rustVersion)
                        } else {
                            stringResource(
                                R.string.bridge_diag_rust_version_unavailable,
                                check.fallbackFormatVersion
                            )
                        },
                        state = if (rustVersion != null) DiagState.PASS else DiagState.PENDING,
                        detail = null
                    )
                }
            }

            Text(
                text = stringResource(R.string.bridge_diag_device_note),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )

            Button(
                onClick = onCheckVersion,
                colors = ButtonDefaults.buttonColors(
                    containerColor = MaterialTheme.colorScheme.primary,
                    contentColor = MaterialTheme.colorScheme.onPrimary
                ),
                modifier = Modifier
                    .height(48.dp)
                    .testTag("check_bridge_version_button")
            ) {
                Icon(
                    imageVector = Icons.Filled.Refresh,
                    contentDescription = null,
                    modifier = Modifier.size(18.dp)
                )
                Spacer(modifier = Modifier.width(8.dp))
                Text(stringResource(R.string.bridge_check_action))
            }
        }
    }
}

private enum class DiagState {
    PASS,
    FAIL,
    PENDING
}

@Composable
private fun JniDiagnosticRow(
    label: String,
    value: String,
    state: DiagState,
    detail: String?
) {
    val tint = when (state) {
        DiagState.PASS -> MaterialTheme.colorScheme.tertiary
        DiagState.FAIL -> MaterialTheme.colorScheme.error
        DiagState.PENDING -> MaterialTheme.colorScheme.secondary
    }
    val icon = when (state) {
        DiagState.PASS -> Icons.Filled.CheckCircle
        DiagState.FAIL -> Icons.Filled.ErrorOutline
        DiagState.PENDING -> Icons.Filled.Schedule
    }

    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.Top
    ) {
        Icon(
            imageVector = icon,
            contentDescription = value,
            tint = tint,
            modifier = Modifier
                .padding(top = 2.dp)
                .size(18.dp)
        )
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(2.dp)
        ) {
            Text(
                text = label,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Text(
                text = value,
                style = MaterialTheme.typography.labelMedium,
                color = tint
            )
            if (!detail.isNullOrBlank()) {
                Text(
                    text = detail,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.error
                )
            }
        }
    }
}

@Composable
private fun BridgeContractCard(onCopySymbol: () -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth(),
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
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Text(
                text = stringResource(R.string.bridge_contract_title),
                style = MaterialTheme.typography.titleLarge,
                color = MaterialTheme.colorScheme.onSurface
            )

            ContractRow(stringResource(R.string.label_package), NativeBridge.PACKAGE_NAME)
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            ContractRow(stringResource(R.string.label_class), NativeBridge.CLASS_NAME)
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            ContractRow(stringResource(R.string.label_method), NativeBridge.METHOD_SIGNATURE)
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            ContractRow(stringResource(R.string.label_library), "lib${NativeBridge.LIBRARY_NAME}.so")
            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            ContractRow(stringResource(R.string.label_return), "jint (Int)")

            Surface(
                color = MaterialTheme.colorScheme.surfaceContainerLow,
                shape = MaterialTheme.shapes.small,
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(start = 12.dp, top = 6.dp, bottom = 6.dp, end = 4.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = stringResource(R.string.label_symbol),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                        Text(
                            text = NativeBridge.JNI_SYMBOL,
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.secondary
                        )
                    }
                    IconButton(
                        onClick = onCopySymbol,
                        modifier = Modifier.testTag("copy_jni_symbol_button")
                    ) {
                        Icon(
                            imageVector = Icons.Filled.ContentCopy,
                            contentDescription = stringResource(R.string.bridge_copy_symbol),
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp)
                        )
                    }
                }
            }

            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)

            val totalSymbols = 1 + NativeBridge.RENDERER_JNI_SYMBOLS.size + NativeBridge.RASTER_JNI_SYMBOLS.size
            Text(
                text = stringResource(
                    R.string.bridge_all_symbols_summary,
                    totalSymbols,
                    NativeBridge.RENDERER_JNI_SYMBOLS.size,
                    NativeBridge.RASTER_JNI_SYMBOLS.size
                ),
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.primary
            )

            JniSymbolGroup(
                title = stringResource(R.string.bridge_renderer_symbols_label),
                symbols = NativeBridge.RENDERER_JNI_SYMBOLS
            )
            JniSymbolGroup(
                title = stringResource(R.string.bridge_raster_symbols_label),
                symbols = NativeBridge.RASTER_JNI_SYMBOLS
            )
        }
    }
}

@Composable
private fun JniSymbolGroup(
    title: String,
    symbols: List<String>
) {
    Surface(
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        shape = MaterialTheme.shapes.small,
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(
            modifier = Modifier.padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(3.dp)
        ) {
            Text(
                text = title,
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onSurface
            )
            symbols.forEach { symbol ->
                Text(
                    text = symbol.removePrefix("Java_com_animcraft_app_NativeBridge_"),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@Composable
private fun ContractRow(label: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Text(
            text = value,
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurface
        )
    }
}

@Composable
private fun AbiTargetsCard() {
    Card(
        modifier = Modifier.fillMaxWidth(),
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
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Icon(
                    imageVector = Icons.Filled.DeveloperBoard,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.secondary,
                    modifier = Modifier.size(20.dp)
                )
                Column {
                    Text(
                        text = stringResource(R.string.bridge_abi_title),
                        style = MaterialTheme.typography.titleLarge,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                    Text(
                        text = stringResource(R.string.bridge_abi_subtitle),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }

            AnimcraftCatalog.abiTargets.forEach { target ->
                AbiTargetTile(target)
            }
        }
    }
}

@Composable
private fun AbiTargetTile(spec: AbiTargetSpec) {
    Surface(
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        shape = MaterialTheme.shapes.medium,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(
            modifier = Modifier.padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically
            ) {
                Text(
                    text = spec.androidAbi,
                    style = MaterialTheme.typography.titleSmall,
                    color = MaterialTheme.colorScheme.primary
                )
                Surface(
                    color = MaterialTheme.colorScheme.secondaryContainer,
                    shape = RoundedCornerShape(6.dp)
                ) {
                    Text(
                        text = "API ${spec.minApi}+",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSecondaryContainer,
                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 3.dp)
                    )
                }
            }
            Text(
                text = "${stringResource(R.string.label_target_rust)}: ${spec.rustTarget}",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurface
            )
            Text(
                text = "${stringResource(R.string.label_linker)}: ${spec.linker}",
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun BridgeLimitationsCard() {
    Card(
        modifier = Modifier.fillMaxWidth(),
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
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Icon(
                    imageVector = Icons.Filled.Info,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.size(20.dp)
                )
                Text(
                    text = stringResource(R.string.bridge_limits_title),
                    style = MaterialTheme.typography.titleLarge,
                    color = MaterialTheme.colorScheme.onSurface
                )
            }

            AnimcraftCatalog.bridgeLimitations.forEach { limit ->
                Row(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.Top
                ) {
                    Box(
                        modifier = Modifier
                            .padding(top = 7.dp)
                            .size(5.dp)
                            .background(
                                color = MaterialTheme.colorScheme.primary,
                                shape = RoundedCornerShape(100.dp)
                            )
                    )
                    Text(
                        text = limit,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }
        }
    }
}

@Composable
private fun HostChecksCard() {
    Card(
        modifier = Modifier.fillMaxWidth(),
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
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                Icon(
                    imageVector = Icons.Filled.Terminal,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.tertiary,
                    modifier = Modifier.size(20.dp)
                )
                Text(
                    text = stringResource(R.string.bridge_checks_title),
                    style = MaterialTheme.typography.titleLarge,
                    color = MaterialTheme.colorScheme.onSurface
                )
            }

            Surface(
                color = MaterialTheme.colorScheme.surfaceContainerLowest,
                shape = MaterialTheme.shapes.small,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(
                    modifier = Modifier.padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    AnimcraftCatalog.hostCheckCommands.forEach { cmd ->
                        Text(
                            text = "$ $cmd",
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.tertiary
                        )
                    }
                }
            }
        }
    }
}
