package io.github.oscarbc96.lola.waiter.table

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import kotlin.math.roundToInt

/** Where a dragged line makes a section of its own. */
internal const val NEW_SECTION = "new"

private val DropColor = Color(0xFFBFE3D3)
private val GhostColor = Color(0xFF13201B)

/** A section and its lines. `key` names it when something is dropped on it. */
internal class Group<T>(
    val key: String,
    val tag: String,
    val title: String,
    val lines: List<T>,
    /** Said in a box when there is nothing in it. */
    val empty: String? = null,
    val header: @Composable RowScope.() -> Unit = {},
)

/** A line under a finger. */
private class Dragged<T>(val line: T, val from: String, val at: Offset)

/**
 * Sections one after another, whose lines are dragged by their grip to another
 * section, or to a new one. Tapping the grip is the way without dragging.
 */
@Composable
internal fun <T> SectionList(
    groups: List<Group<T>>,
    id: (T) -> String,
    name: (T) -> String,
    /** What the grip of a line says, or `null` if it does not move. */
    grip: (T) -> String?,
    onGrip: (T) -> Unit,
    onMove: (T, String) -> Unit,
    newSection: String?,
    newSectionDrop: String,
    onNewSection: () -> Unit,
    content: @Composable RowScope.(T) -> Unit,
) {
    val bounds = remember { mutableStateMapOf<String, Rect>() }
    var dragged by remember { mutableStateOf<Dragged<T>?>(null) }
    var origin by remember { mutableStateOf(Offset.Zero) }
    val keys by rememberUpdatedState(groups.map { it.key } + NEW_SECTION)
    val move by rememberUpdatedState(onMove)
    fun over(at: Offset) = keys.firstOrNull { bounds[it]?.contains(at) == true }
    // The line can leave under the finger, or go out: its grip is then gone, and
    // no drag callback comes.
    val lost = dragged?.let { found ->
        groups.none { group ->
            group.key == found.from &&
                group.lines.any { id(it) == id(found.line) && grip(it) != null }
        }
    } == true
    SideEffect { if (lost) dragged = null }
    val target = dragged?.let { over(it.at) }?.takeIf { it != dragged?.from }

    Box(Modifier.fillMaxWidth().onGloballyPositioned { origin = it.positionInRoot() }) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            groups.forEach { group ->
                key(group.key) {
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .testTag(group.tag)
                            .onGloballyPositioned { bounds[group.key] = it.boundsInRoot() }
                            .background(
                                if (target == group.key) DropColor else Color.Transparent,
                                RoundedCornerShape(12.dp),
                            ),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Row(
                            Modifier.fillMaxWidth().heightIn(min = 32.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(group.title, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                            group.header(this)
                        }
                        if (group.lines.isEmpty()) {
                            group.empty?.let { Dashed(it) }
                        } else {
                            Card {
                                group.lines.forEach { line ->
                                    key(id(line)) {
                                        Row(
                                            Modifier.fillMaxWidth().heightIn(min = 50.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                        ) {
                                            content(line)
                                            grip(line)?.let { label ->
                                                Grip(
                                                    label,
                                                    onTap = { onGrip(line) },
                                                    onStart = { dragged = Dragged(line, group.key, it) },
                                                    onDrag = { amount ->
                                                        dragged = dragged?.let {
                                                            Dragged(it.line, it.from, it.at + amount)
                                                        }
                                                    },
                                                    onEnd = { dropped ->
                                                        val found = dragged
                                                        dragged = null
                                                        val on = found?.let { over(it.at) }
                                                        if (dropped && found != null && on != null && on != found.from) {
                                                            move(found.line, on)
                                                        }
                                                    },
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (newSection != null) {
                Box(Modifier.onGloballyPositioned { bounds[NEW_SECTION] = it.boundsInRoot() }) {
                    Dashed(
                        if (dragged == null) newSection else newSectionDrop,
                        Modifier.testTag("new-section").clickable(onClick = onNewSection),
                        if (target == NEW_SECTION) DropColor else Color.Transparent,
                    )
                }
            }
        }
        dragged?.let { found ->
            Surface(
                Modifier
                    .offset {
                        val at = found.at - origin
                        // Never off the left edge: the name must be read.
                        IntOffset((at.x - 220.dp.toPx()).coerceAtLeast(0f).roundToInt(), (at.y - 24.dp.toPx()).roundToInt())
                    }
                    .testTag("dragged")
                    .width(250.dp)
                    .rotate(-2f),
                shape = RoundedCornerShape(12.dp),
                color = GhostColor,
                contentColor = Color.White,
                shadowElevation = 8.dp,
            ) {
                Text(name(found.line), Modifier.padding(12.dp), fontSize = 18.sp, fontWeight = FontWeight.Bold)
            }
        }
    }
}

/** The white card the lines of a section sit on. */
@Composable
internal fun Card(content: @Composable ColumnScope.() -> Unit) {
    Surface(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.surface,
    ) {
        Column(content = content)
    }
}

@Composable
private fun Dashed(text: String, modifier: Modifier = Modifier, fill: Color = Color.Transparent) {
    Surface(
        modifier.fillMaxWidth().heightIn(min = 52.dp),
        shape = RoundedCornerShape(12.dp),
        color = fill,
        border = BorderStroke(2.dp, LolaThemeTokens.colors.outline),
    ) {
        Box(Modifier.padding(12.dp), contentAlignment = Alignment.Center) {
            Text(text, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

/** Six dots. A tap opens the choices; dragging takes the line along. */
@Composable
private fun Grip(
    label: String,
    onTap: () -> Unit,
    onStart: (Offset) -> Unit,
    onDrag: (Offset) -> Unit,
    onEnd: (dropped: Boolean) -> Unit,
) {
    var place by remember { mutableStateOf<LayoutCoordinates?>(null) }
    val start by rememberUpdatedState(onStart)
    val drag by rememberUpdatedState(onDrag)
    val end by rememberUpdatedState(onEnd)
    val tap by rememberUpdatedState(onTap)
    val ink = LolaThemeTokens.colors.ink
    Box(
        Modifier
            .size(48.dp)
            .testTag("grip")
            .semantics { contentDescription = label }
            .onGloballyPositioned { place = it }
            .pointerInput(Unit) {
                detectDragGestures(
                    onDragStart = { at -> place?.let { start(it.positionInRoot() + at) } },
                    onDragEnd = { end(true) },
                    onDragCancel = { end(false) },
                ) { change, amount ->
                    change.consume()
                    drag(amount)
                }
            }
            .clickable { tap() },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(12.dp, 20.dp)) {
            for (column in 0..1) {
                for (row in 0..2) {
                    drawCircle(
                        ink,
                        radius = 2.dp.toPx(),
                        center = Offset((2 + column * 8).dp.toPx(), (3 + row * 7).dp.toPx()),
                    )
                }
            }
        }
    }
}
