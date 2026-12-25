package io.github.oscarbc96.lola.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.graphics.Color
import androidx.compose.material3.IconButton
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.border
import androidx.compose.foundation.background
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.TableTile
import io.github.oscarbc96.lola.core.TileStatus
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaThemeTokens

/** A table: its number, its state in words, and an icon when it is not sent. */
@Composable
internal fun TableTile(tile: TableTile, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val colors = LolaThemeTokens.colors
    val (background, content) = when (tile.status) {
        TileStatus.UNSENT, TileStatus.READY -> colors.amber to LolaLight.ink
        TileStatus.BUSY, TileStatus.DRAFT, TileStatus.SENDING -> colors.primary to colors.onPrimary
        TileStatus.FREE -> colors.surface to colors.ink
    }
    Surface(
        onClick = onClick,
        modifier = modifier.heightIn(min = 84.dp).testTag("table-tile"),
        shape = RoundedCornerShape(10.dp),
        color = background,
        contentColor = content,
    ) {
        Column(
            Modifier.padding(vertical = 8.dp, horizontal = 2.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Text(tile.name, fontSize = 32.sp, fontWeight = FontWeight.Bold)
            if (tile.status == TileStatus.UNSENT) {
                // The label says it too: the icon never stands on colour alone.
                Icon(Icons.Filled.Warning, contentDescription = null, Modifier.size(16.dp))
            }
            Text(tile.label, fontSize = 13.sp, textAlign = TextAlign.Center)
        }
    }
}

/**
 * An article of the menu in the colour of its category: its price as text, how
 * many are in the order with a way to take one off, and what clashes with the
 * allergies of the table in words. A chosen one is filled and has its number.
 */
@Composable
internal fun ArticleTile(
    name: String,
    detail: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color? = null,
    onLongClick: (() -> Unit)? = null,
    enabled: Boolean = true,
    count: Int = 0,
    warning: String? = null,
    removeLabel: String = "",
    onRemove: () -> Unit = {},
    clashing: List<Allergen> = emptyList(),
) {
    val colors = LolaThemeTokens.colors
    val shape = RoundedCornerShape(12.dp)
    val (background, content) = when {
        count > 0 -> colors.primary to colors.onPrimary
        !enabled -> colors.disabled to colors.onDisabled
        tint != null -> tint to LolaLight.ink
        else -> colors.surface to colors.ink
    }
    Surface(
        modifier = modifier
            .heightIn(min = 100.dp)
            .clip(shape)
            .combinedClickable(onClick = onClick, onLongClick = onLongClick)
            .semantics { selected = count > 0 }
            .testTag("article-tile"),
        shape = shape,
        color = background,
        contentColor = content,
        border = warning?.let { BorderStroke(3.dp, LolaLight.onDangerContainer) },
    ) {
        Box(Modifier.fillMaxSize()) {
            Column(
                Modifier.fillMaxSize().padding(12.dp),
                verticalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    name,
                    Modifier.padding(end = if (count > 0) 30.dp else 0.dp),
                    fontSize = 19.sp,
                    lineHeight = 22.sp,
                    fontWeight = FontWeight.SemiBold,
                )
                Column(Modifier.padding(end = if (count > 0) 40.dp else 0.dp)) {
                    warning?.let {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            if (clashing.isEmpty()) {
                                Icon(Icons.Filled.Warning, contentDescription = null, Modifier.size(16.dp))
                            }
                            clashing.forEach { allergen -> AllergenIcon(allergen, 22.dp) }
                            Text(it, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                    Text(detail, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                }
            }
            if (count > 0) {
                Text(
                    "$count",
                    Modifier.align(Alignment.TopEnd).padding(top = 6.dp, end = 14.dp),
                    fontSize = 32.sp,
                    fontWeight = FontWeight.Bold,
                )
                IconButton(
                    onClick = onRemove,
                    modifier = Modifier
                        .align(Alignment.BottomEnd)
                        .padding(4.dp)
                        .size(LolaMinTouchTarget)
                        .semantics { contentDescription = removeLabel },
                ) {
                    Box(
                        Modifier.size(30.dp).border(2.5.dp, content, CircleShape),
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(Modifier.size(width = 14.dp, height = 2.5.dp).background(content))
                    }
                }
            }
        }
    }
}

/** A warning above a screen: no connection, a station that is not there. */
@Composable
internal fun ConnectionBanner(text: String, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier.fillMaxWidth().testTag("banner"),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.amber,
        contentColor = LolaLight.ink,
    ) {
        Row(
            Modifier.padding(12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Warning, contentDescription = null)
            Text(text, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

/** What was just done, with the way back. */
@Composable
internal fun UndoBar(text: String, undo: String, onUndo: () -> Unit, modifier: Modifier = Modifier) {
    val colors = LolaThemeTokens.colors
    Surface(
        modifier = modifier.fillMaxWidth().testTag("undo-bar"),
        shape = RoundedCornerShape(12.dp),
        color = colors.ink,
        contentColor = colors.ground,
    ) {
        Row(
            Modifier.padding(start = 16.dp, end = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text, Modifier.weight(1f))
            TextButton(onClick = onUndo, modifier = Modifier.heightIn(min = LolaMinTouchTarget)) {
                Text(undo, color = colors.amber, fontWeight = FontWeight.Bold)
            }
        }
    }
}
