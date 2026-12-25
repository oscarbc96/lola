package io.github.oscarbc96.lola.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalDensity

/** A cell can get this much narrower, for its text, before a column goes. */
private const val SLACK = 0.3f

/** How many of [normal] columns fit text at [scale] without breaking its words. */
internal fun columnsAt(scale: Float, normal: Int): Int =
    (normal / scale + SLACK).toInt().coerceIn(1, normal)

/** [columnsAt] the text size of the system. */
@Composable
internal fun columns(normal: Int): Int = columnsAt(LocalDensity.current.fontScale, normal)
