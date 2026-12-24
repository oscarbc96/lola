package io.github.oscarbc96.lola.ui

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
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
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

/** An article of the menu with its price as text. */
@Composable
internal fun ArticleTile(
    name: String,
    detail: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = 72.dp).testTag("article-tile"),
        shape = RoundedCornerShape(10.dp),
        color = if (enabled) colors.surface else colors.disabled,
        contentColor = if (enabled) colors.ink else colors.onDisabled,
    ) {
        Column(Modifier.padding(10.dp), verticalArrangement = Arrangement.SpaceBetween) {
            Text(name, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
            Text(detail, fontSize = 13.sp)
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
