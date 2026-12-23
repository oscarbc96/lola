package io.github.oscarbc96.lola.theme

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

/** Smallest size of anything a waiter taps. */
internal val LolaMinTouchTarget = 48.dp

/** The full palette; Material roles cover only part of it. */
internal data class LolaColors(
    val ground: Color,
    val ink: Color,
    val surface: Color,
    val outline: Color,
    val primary: Color,
    val onPrimary: Color,
    val amber: Color,
    val disabled: Color,
    val onDisabled: Color,
    val chip: Color,
    val dangerContainer: Color,
    val onDangerContainer: Color,
    val allergy: Color,
    val onAllergy: Color,
)

internal val LolaLight = LolaColors(
    ground = Color(0xFFEEF1F0),
    ink = Color(0xFF13201B),
    surface = Color(0xFFFFFFFF),
    outline = Color(0xFFD5DDD9),
    primary = Color(0xFF0A6847),
    onPrimary = Color(0xFFFFFFFF),
    amber = Color(0xFFFFC247),
    disabled = Color(0xFFE3E9E6),
    onDisabled = Color(0xFF5A6862),
    chip = Color(0xFFD5DDD9),
    dangerContainer = Color(0xFFF6E3E0),
    onDangerContainer = Color(0xFF8E2115),
    allergy = Color(0xFFB3261E),
    onAllergy = Color(0xFFFFFFFF),
)

/** The dark palette of the kitchen screens. */
internal val LolaDark = LolaColors(
    ground = Color(0xFF0F1714),
    ink = Color(0xFFEEF1F0),
    surface = Color(0xFF212E28),
    outline = Color(0xFF33453D),
    primary = Color(0xFF2FBF8A),
    onPrimary = Color(0xFF0F1714),
    amber = Color(0xFFFFC247),
    disabled = Color(0xFF212E28),
    onDisabled = Color(0xFF9AAAA3),
    chip = Color(0xFF33453D),
    dangerContainer = Color(0xFF8E2115),
    onDangerContainer = Color(0xFFF6E3E0),
    allergy = Color(0xFFB3261E),
    onAllergy = Color(0xFFFFFFFF),
)
