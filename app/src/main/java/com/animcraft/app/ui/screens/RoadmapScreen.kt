package com.animcraft.app.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Layers
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.animcraft.app.R
import com.animcraft.app.data.AnimcraftCatalog
import com.animcraft.app.data.RoadmapStage
import com.animcraft.app.data.StageStatus
import com.animcraft.app.ui.AnimcraftUiState
import com.animcraft.app.ui.RoadmapFilter

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RoadmapScreen(
    uiState: AnimcraftUiState,
    onFilterSelected: (RoadmapFilter) -> Unit,
    onStageClicked: (RoadmapStage) -> Unit,
    onDismissStageDetail: () -> Unit,
    onBack: () -> Unit = {}
) {
    val activeStage = uiState.selectedStage
    BackHandler(enabled = activeStage != null) {
        onDismissStageDetail()
    }

    Column(modifier = Modifier.fillMaxSize()) {
        SubPageHeader(
            title = stringResource(R.string.roadmap_title),
            subtitle = stringResource(R.string.roadmap_subtitle),
            onBack = onBack,
            backTestTag = "roadmap_back_button"
        )

        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .testTag("roadmap_screen_list"),
            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {

        item {
            ProductPrincipleCard()
        }

        item {
            LazyRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                item {
                    FilterChip(
                        selected = uiState.roadmapFilter == RoadmapFilter.ALL,
                        onClick = { onFilterSelected(RoadmapFilter.ALL) },
                        label = { Text(stringResource(R.string.filter_all)) },
                        colors = FilterChipDefaults.filterChipColors(
                            selectedContainerColor = MaterialTheme.colorScheme.primaryContainer,
                            selectedLabelColor = MaterialTheme.colorScheme.onPrimaryContainer
                        ),
                        modifier = Modifier.testTag("roadmap_filter_all")
                    )
                }
                item {
                    FilterChip(
                        selected = uiState.roadmapFilter == RoadmapFilter.ACTIVE,
                        onClick = { onFilterSelected(RoadmapFilter.ACTIVE) },
                        label = { Text(stringResource(R.string.filter_active)) },
                        colors = FilterChipDefaults.filterChipColors(
                            selectedContainerColor = MaterialTheme.colorScheme.primaryContainer,
                            selectedLabelColor = MaterialTheme.colorScheme.onPrimaryContainer
                        ),
                        modifier = Modifier.testTag("roadmap_filter_active")
                    )
                }
                item {
                    FilterChip(
                        selected = uiState.roadmapFilter == RoadmapFilter.PLANNED,
                        onClick = { onFilterSelected(RoadmapFilter.PLANNED) },
                        label = { Text(stringResource(R.string.filter_planned)) },
                        colors = FilterChipDefaults.filterChipColors(
                            selectedContainerColor = MaterialTheme.colorScheme.primaryContainer,
                            selectedLabelColor = MaterialTheme.colorScheme.onPrimaryContainer
                        ),
                        modifier = Modifier.testTag("roadmap_filter_planned")
                    )
                }
            }
        }

        items(
            items = uiState.filteredStages,
            key = { it.number }
        ) { stage ->
            RoadmapStageCard(
                stage = stage,
                onClick = { onStageClicked(stage) }
            )
        }

        item {
            DefinitionOfDoneCard()
        }

        item {
            Spacer(modifier = Modifier.height(8.dp))
        }
        }
    }

    if (activeStage != null) {
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ModalBottomSheet(
            onDismissRequest = onDismissStageDetail,
            sheetState = sheetState,
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh
        ) {
            StageDetailSheetContent(
                stage = activeStage,
                onClose = onDismissStageDetail
            )
        }
    }
}

@Composable
private fun ProductPrincipleCard() {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = MaterialTheme.colorScheme.secondaryContainer.copy(alpha = 0.35f),
        shape = MaterialTheme.shapes.large,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.secondary.copy(alpha = 0.4f))
    ) {
        Row(
            modifier = Modifier.padding(16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalAlignment = Alignment.Top
        ) {
            Box(
                modifier = Modifier
                    .size(40.dp)
                    .background(
                        color = MaterialTheme.colorScheme.secondaryContainer,
                        shape = MaterialTheme.shapes.small
                    ),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = Icons.Filled.Layers,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.secondary,
                    modifier = Modifier.size(22.dp)
                )
            }
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = stringResource(R.string.product_principle_title),
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.onSurface
                )
                Text(
                    text = stringResource(R.string.product_principle_body),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@Composable
private fun RoadmapStageCard(
    stage: RoadmapStage,
    onClick: () -> Unit
) {
    val borderColor = when (stage.status) {
        StageStatus.COMPLETED -> MaterialTheme.colorScheme.tertiary.copy(alpha = 0.6f)
        StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.primary.copy(alpha = 0.65f)
        StageStatus.PLANNED -> MaterialTheme.colorScheme.outlineVariant
    }
    val cardContainer = when (stage.status) {
        StageStatus.COMPLETED -> MaterialTheme.colorScheme.tertiaryContainer.copy(alpha = 0.22f)
        StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.28f)
        StageStatus.PLANNED -> MaterialTheme.colorScheme.surfaceContainer
    }
    val badgeBg = when (stage.status) {
        StageStatus.COMPLETED -> MaterialTheme.colorScheme.tertiary
        StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.primary
        StageStatus.PLANNED -> MaterialTheme.colorScheme.surfaceContainerHighest
    }
    val badgeFg = when (stage.status) {
        StageStatus.COMPLETED -> MaterialTheme.colorScheme.onTertiary
        StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.onPrimary
        StageStatus.PLANNED -> MaterialTheme.colorScheme.onSurfaceVariant
    }

    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .testTag("roadmap_stage_${stage.number}"),
        shape = MaterialTheme.shapes.medium,
        colors = CardDefaults.cardColors(containerColor = cardContainer),
        border = BorderStroke(1.dp, borderColor)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Surface(
                color = badgeBg,
                shape = RoundedCornerShape(10.dp),
                modifier = Modifier.size(44.dp)
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Text(
                        text = stage.number.toString().padStart(2, '0'),
                        style = MaterialTheme.typography.labelMedium,
                        color = badgeFg
                    )
                }
            }

            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(3.dp)
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    Text(
                        text = stage.name,
                        style = MaterialTheme.typography.titleSmall,
                        color = MaterialTheme.colorScheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f, fill = false)
                    )
                    if (stage.status != StageStatus.PLANNED) {
                        val chipBg = if (stage.status == StageStatus.COMPLETED) {
                            MaterialTheme.colorScheme.tertiaryContainer
                        } else {
                            MaterialTheme.colorScheme.primaryContainer
                        }
                        val chipFg = if (stage.status == StageStatus.COMPLETED) {
                            MaterialTheme.colorScheme.onTertiaryContainer
                        } else {
                            MaterialTheme.colorScheme.onPrimaryContainer
                        }
                        val chipLabelRes = if (stage.status == StageStatus.COMPLETED) {
                            R.string.status_completed
                        } else {
                            R.string.status_verification_pending
                        }
                        Surface(
                            color = chipBg,
                            shape = RoundedCornerShape(100.dp)
                        ) {
                            Text(
                                text = stringResource(chipLabelRes),
                                style = MaterialTheme.typography.labelSmall,
                                color = chipFg,
                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp)
                            )
                        }
                    }
                }
                Text(
                    text = stage.criteria,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis
                )
            }

            Icon(
                imageVector = Icons.AutoMirrored.Filled.KeyboardArrowRight,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(20.dp)
            )
        }
    }
}

@Composable
private fun DefinitionOfDoneCard() {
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
                text = stringResource(R.string.dod_title),
                style = MaterialTheme.typography.titleLarge,
                color = MaterialTheme.colorScheme.onSurface
            )
            AnimcraftCatalog.definitionOfDone.forEachIndexed { index, item ->
                Row(
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                    verticalAlignment = Alignment.Top
                ) {
                    Text(
                        text = "${index + 1}.",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.primary
                    )
                    Text(
                        text = item,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                }
            }
            Surface(
                color = MaterialTheme.colorScheme.surfaceContainerHigh,
                shape = MaterialTheme.shapes.small,
                modifier = Modifier.fillMaxWidth()
            ) {
                Text(
                    text = stringResource(R.string.dod_note),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(12.dp)
                )
            }
        }
    }
}

@Composable
private fun StageDetailSheetContent(
    stage: RoadmapStage,
    onClose: () -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 24.dp, vertical = 8.dp)
            .padding(bottom = 24.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp)
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            val statusBg = when (stage.status) {
                StageStatus.COMPLETED -> MaterialTheme.colorScheme.tertiaryContainer
                StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.primaryContainer
                StageStatus.PLANNED -> MaterialTheme.colorScheme.surfaceContainerHighest
            }
            val statusFg = when (stage.status) {
                StageStatus.COMPLETED -> MaterialTheme.colorScheme.onTertiaryContainer
                StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.onPrimaryContainer
                StageStatus.PLANNED -> MaterialTheme.colorScheme.onSurfaceVariant
            }
            val statusIconTint = when (stage.status) {
                StageStatus.COMPLETED -> MaterialTheme.colorScheme.tertiary
                StageStatus.VERIFICATION_PENDING -> MaterialTheme.colorScheme.primary
                StageStatus.PLANNED -> MaterialTheme.colorScheme.onSurfaceVariant
            }
            val statusLabelRes = when (stage.status) {
                StageStatus.COMPLETED -> R.string.status_completed
                StageStatus.VERIFICATION_PENDING -> R.string.status_verification_pending
                StageStatus.PLANNED -> R.string.status_planned
            }
            Surface(
                color = statusBg,
                shape = RoundedCornerShape(100.dp)
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Icon(
                        imageVector = if (stage.status == StageStatus.COMPLETED) {
                            Icons.Filled.CheckCircle
                        } else {
                            Icons.Filled.Schedule
                        },
                        contentDescription = null,
                        tint = statusIconTint,
                        modifier = Modifier.size(16.dp)
                    )
                    Text(
                        text = stringResource(R.string.stage_badge, stage.number),
                        style = MaterialTheme.typography.labelMedium,
                        color = statusFg
                    )
                }
            }
            Text(
                text = stringResource(statusLabelRes),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }

        Text(
            text = stage.name,
            style = MaterialTheme.typography.headlineSmall,
            color = MaterialTheme.colorScheme.onSurface
        )

        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                text = stringResource(R.string.criteria_heading),
                style = MaterialTheme.typography.titleSmall,
                color = MaterialTheme.colorScheme.secondary
            )
            Text(
                text = stage.criteria,
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }

        Button(
            onClick = onClose,
            modifier = Modifier
                .fillMaxWidth()
                .height(48.dp)
                .testTag("close_stage_sheet_button")
        ) {
            Text(stringResource(R.string.action_close))
        }
    }
}
