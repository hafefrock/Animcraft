package com.animcraft.app.ui.theme

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.unit.dp

private val AnimcraftDarkColorScheme = darkColorScheme(
    primary = KeyframePrimary,
    onPrimary = KeyframeOnPrimary,
    primaryContainer = KeyframePrimaryContainer,
    onPrimaryContainer = KeyframeOnPrimaryContainer,
    secondary = BlueprintSecondary,
    onSecondary = BlueprintOnSecondary,
    secondaryContainer = BlueprintSecondaryContainer,
    onSecondaryContainer = BlueprintOnSecondaryContainer,
    tertiary = CelTertiary,
    onTertiary = CelOnTertiary,
    tertiaryContainer = CelTertiaryContainer,
    onTertiaryContainer = CelOnTertiaryContainer,
    error = StudioError,
    onError = StudioOnError,
    errorContainer = StudioErrorContainer,
    onErrorContainer = StudioOnErrorContainer,
    background = StudioBackground,
    onBackground = StudioOnSurface,
    surface = StudioSurface,
    onSurface = StudioOnSurface,
    surfaceVariant = StudioSurfaceHigh,
    onSurfaceVariant = StudioOnSurfaceVariant,
    surfaceContainerLowest = StudioBackground,
    surfaceContainerLow = StudioSurfaceLow,
    surfaceContainer = StudioSurfaceContainer,
    surfaceContainerHigh = StudioSurfaceHigh,
    surfaceContainerHighest = StudioSurfaceHighest,
    outline = StudioOutline,
    outlineVariant = StudioOutlineVariant
)

private val AnimcraftShapes = Shapes(
    extraSmall = RoundedCornerShape(6.dp),
    small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(14.dp),
    large = RoundedCornerShape(20.dp),
    extraLarge = RoundedCornerShape(28.dp)
)

@Composable
fun AnimcraftTheme(
    content: @Composable () -> Unit
) {
    MaterialTheme(
        colorScheme = AnimcraftDarkColorScheme,
        typography = AnimcraftTypography,
        shapes = AnimcraftShapes,
        content = content
    )
}
