package io.github.oscarbc96.lola.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf

/** The full Lola palette for screens that need more than Material roles. */
internal val LocalLolaColors = staticCompositionLocalOf { LolaLight }

/** Read the full palette (amber, chip, allergy...) inside a [LolaTheme]. */
internal object LolaThemeTokens {
    val colors: LolaColors
        @Composable
        @ReadOnlyComposable
        get() = LocalLolaColors.current
}

private fun LolaColors.scheme(base: ColorScheme): ColorScheme = base.copy(
    primary = primary,
    onPrimary = onPrimary,
    secondary = amber,
    onSecondary = LolaLight.ink,
    background = ground,
    onBackground = ink,
    surface = surface,
    onSurface = ink,
    surfaceVariant = chip,
    onSurfaceVariant = ink,
    surfaceContainer = surface,
    surfaceContainerHigh = surface,
    surfaceContainerHighest = chip,
    outline = outline,
    outlineVariant = outline,
    error = allergy,
    onError = onAllergy,
    errorContainer = dangerContainer,
    onErrorContainer = onDangerContainer,
)

// System font for now.
@Composable
internal fun LolaTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    val colors = if (darkTheme) LolaDark else LolaLight
    CompositionLocalProvider(LocalLolaColors provides colors) {
        MaterialTheme(
            colorScheme = colors.scheme(if (darkTheme) darkColorScheme() else lightColorScheme()),
            content = content,
        )
    }
}
