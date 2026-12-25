package io.github.oscarbc96.lola.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import io.github.oscarbc96.lola.core.Allergen

/** The drawing of an allergen on a disc of its own colour. */
private class Badge(val color: Color, val icon: ImageVector)

private fun badge(name: String, color: Long, path: String) = Badge(
    Color(color),
    ImageVector.Builder(name, 24.dp, 24.dp, 24f, 24f)
        .addPath(
            addPathNodes(path),
            stroke = SolidColor(Color.White),
            strokeLineWidth = 1.8f,
            strokeLineCap = StrokeCap.Round,
            strokeLineJoin = StrokeJoin.Round,
        )
        .build(),
)

private const val GRAIN = "M12 22V10M12 10c-2.6-1.7-2.6-5.3 0-8 2.6 2.7 2.6 6.3 0 8z" +
    "M12 15.5c-3.2 0-5.3-1.7-5.3-5 3.2 0 5.3 1.7 5.3 5zM12 15.5c3.2 0 5.3-1.7 5.3-5-3.2 0-5.3 1.7-5.3 5z" +
    "M12 21c-3.2 0-5.3-1.7-5.3-5 3.2 0 5.3 1.7 5.3 5zM12 21c3.2 0 5.3-1.7 5.3-5-3.2 0-5.3 1.7-5.3 5z"
private const val BOTTLE = "M9 2h6M10 2v4.5L7 11v11h10V11l-3-4.5V2M7 14.5h10"
private const val EGG = "M12 2.5c3.7 0 7 6 7 11a7 7 0 0 1-14 0c0-5 3.3-11 7-11z"
private const val NUT = "M12 5V2M3.5 11c0-3.8 3.7-6 8.5-6s8.5 2.2 8.5 6z" +
    "M5.5 11c0 5.5 3.2 9.5 6.5 11 3.3-1.5 6.5-5.5 6.5-11"
private const val PEANUT = "M12 2c3 0 4.8 2.2 4.8 5 0 2-1 3-1 4.5s1.7 2.5 1.7 5.2c0 3-2.5 5.3-5.5 5.3" +
    "s-5.5-2.3-5.5-5.3c0-2.7 1.7-3.7 1.7-5.2S7.2 9 7.2 7c0-2.8 1.8-5 4.8-5z" +
    "M11 6.5h.01M13.5 9h.01M10.5 15.5h.01M13.5 17.5h.01"
private const val FISH = "M16 12c-2 3.7-4.5 5.5-7.5 5.5S3 15.7 1.5 12C3 8.3 5.5 6.5 8.5 6.5S14 8.3 16 12z" +
    "M16 12l6-5v10zM6.5 11h.01"
private const val CRAB = "M12 10.5c4 0 6.5 2 6.5 5s-3 5.5-6.5 5.5-6.5-2.5-6.5-5.5 2.5-5 6.5-5z" +
    "M6.5 11.8C3 10 2 6.5 4 2.5l2 3 2.5-1c.2 2.5-.7 4-2.7 4.5" +
    "M17.5 11.8C21 10 22 6.5 20 2.5l-2 3-2.5-1c-.2 2.5.7 4 2.7 4.5M10 14.5h.01M14 14.5h.01"
private const val SHELL = "M12 20L2.5 11.5C3 6.5 7 3.5 12 3.5s9 3 9.5 8zM12 20V3.5M12 20L7 5M12 20l5-15M9 20.5h6"
private const val POD = "M3 21C1.5 12.5 10.5 1.5 21 3c1.5 10.5-9.5 19.5-18 18z" +
    "M6.4 16a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0 -3.2 0z" +
    "M10.4 12a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0 -3.2 0z" +
    "M14.4 8a1.6 1.6 0 1 0 3.2 0a1.6 1.6 0 1 0 -3.2 0z"
private const val STALK = "M8.5 22c-1.5-4-1-8.5 0-12M15.5 22c1.5-4 1-8.5 0-12M12 22V9M8.5 22h7" +
    "M8.5 10C4.5 10 3.5 7 5 5c.5-2.5 4-3.5 7-1.3C15 1.5 18.5 2.5 19 5c1.5 2 .5 5-3.5 5z"
private const val JAR = "M10.5 2h3l.7 5H9.8zM8.5 7h7L17 11v11H7V11zM7 14h10M7 18.5h10"
private const val SEEDS = "M12 2.5c2 2.5 2.7 4 2.7 5.3a2.7 2.7 0 0 1-5.4 0c0-1.3.7-2.8 2.7-5.3z" +
    "M6.5 12.5c2 2.5 2.7 4 2.7 5.3a2.7 2.7 0 0 1-5.4 0c0-1.3.7-2.8 2.7-5.3z" +
    "M17.5 12.5c2 2.5 2.7 4 2.7 5.3a2.7 2.7 0 0 1-5.4 0c0-1.3.7-2.8 2.7-5.3z"
private const val GLASS = "M7 2.5h10c.7 5.5-1 10-5 10s-5.7-4.5-5-10zM12 12.5V21M8 21.5h8M7 7h10"
private const val BEANS = "M4 8a4 4 0 1 0 8 0a4 4 0 1 0 -8 0z" +
    "M13 9.5a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0z" +
    "M7.5 17a4 4 0 1 0 8 0a4 4 0 1 0 -8 0zM8 7.5h.01M16.5 9h.01M11.5 16.5h.01"

private val badges: Map<Allergen, Badge> by lazy {
    Allergen.entries.associateWith {
        when (it) {
            Allergen.GLUTEN -> badge("gluten", 0xFF8A5A00, GRAIN)
            Allergen.MILK -> badge("milk", 0xFF1F5FA8, BOTTLE)
            Allergen.EGGS -> badge("eggs", 0xFFA34A00, EGG)
            Allergen.NUTS -> badge("nuts", 0xFF7A3E1D, NUT)
            Allergen.PEANUTS -> badge("peanuts", 0xFF94491A, PEANUT)
            Allergen.FISH -> badge("fish", 0xFF0F6A80, FISH)
            Allergen.CRUSTACEANS -> badge("crustaceans", 0xFFB3261E, CRAB)
            Allergen.MOLLUSCS -> badge("molluscs", 0xFF6B4C9A, SHELL)
            Allergen.SOYBEANS -> badge("soybeans", 0xFF3F7A1E, POD)
            Allergen.CELERY -> badge("celery", 0xFF2C7A45, STALK)
            Allergen.MUSTARD -> badge("mustard", 0xFF7D6400, JAR)
            Allergen.SESAME -> badge("sesame", 0xFF80603A, SEEDS)
            Allergen.SULPHITES -> badge("sulphites", 0xFF8C2F5E, GLASS)
            Allergen.LUPIN -> badge("lupin", 0xFFA06A00, BEANS)
        }
    }
}

/** The order of the allergy sheet: the most usual first. */
internal val allergensInOrder = listOf(
    Allergen.GLUTEN, Allergen.MILK, Allergen.EGGS, Allergen.NUTS,
    Allergen.PEANUTS, Allergen.FISH, Allergen.CRUSTACEANS, Allergen.MOLLUSCS,
    Allergen.SOYBEANS, Allergen.CELERY, Allergen.MUSTARD, Allergen.SESAME,
    Allergen.SULPHITES, Allergen.LUPIN,
)

/**
 * The icon of an allergen. Its name always goes beside it, so a screen reader is
 * not told twice.
 */
@Composable
internal fun AllergenIcon(allergen: Allergen, size: Dp, modifier: Modifier = Modifier, outlined: Boolean = false) {
    val badge = badges.getValue(allergen)
    val edge = if (outlined) Modifier.border(2.dp, Color.White, CircleShape) else Modifier
    Box(modifier.size(size).background(badge.color, CircleShape).then(edge)) {
        Icon(
            badge.icon,
            contentDescription = null,
            Modifier.fillMaxSize().padding(size * 0.16f),
            tint = Color.White,
        )
    }
}
