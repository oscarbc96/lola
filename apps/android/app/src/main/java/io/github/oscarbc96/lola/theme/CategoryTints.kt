package io.github.oscarbc96.lola.theme

import androidx.compose.ui.graphics.Color

/**
 * The colours of the categories, in the order of the menu. All are light enough
 * for the dark ink. Colour only helps the eye: the tab says the category.
 */
private val categoryTints = listOf(
    Color(0xFFFFE9A8),
    Color(0xFFFFE0B8),
    Color(0xFFCFE6F5),
    Color(0xFFD3EBC4),
    Color(0xFFF0D3E6),
    Color(0xFFE5D6F2),
    Color(0xFFF9D3C4),
    Color(0xFFF3EDB8),
)

/** No category, no colour. */
internal fun categoryTint(index: Int): Color? =
    if (index < 0) null else categoryTints[index % categoryTints.size]

/** A person of the daily menu who already has dishes. */
internal val LolaDone = Color(0xFFBFE0D0)

/** Behind a part of a dish that goes in. */
internal val LolaPartIn = Color(0xFFCFE6DA)
