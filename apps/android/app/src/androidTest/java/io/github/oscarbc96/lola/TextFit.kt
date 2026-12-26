package io.github.oscarbc96.lola

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.text.TextLayoutResult

/** Why the text of the node does not read whole. */
internal fun ComposeTestRule.cut(node: SemanticsNode): String? {
    val layouts = mutableListOf<TextLayoutResult>()
    val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action ?: return null
    runOnUiThread { read(layouts) }
    val layout = layouts.firstOrNull() ?: return null
    val text = layout.layoutInput.text.text
    val split = (0 until layout.lineCount - 1).map { layout.getLineEnd(it) }
        .any { it in 1 until text.length && text[it - 1].isLetterOrDigit() && text[it].isLetterOrDigit() }
    val hidden = !scrolls(node) && node.boundsInRoot.height + 1 < node.size.height
    return when {
        overflows(layout) || (0 until layout.lineCount).any(layout::isLineEllipsized) -> "'$text' is cut"
        split -> "'$text' breaks a word"
        hidden -> "'$text' is partly hidden"
        else -> null
    }
}

/** Why the lines of the text run into each other: they are closer than the letters are tall. */
internal fun ComposeTestRule.crowded(node: SemanticsNode): String? {
    val layouts = mutableListOf<TextLayoutResult>()
    val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action ?: return null
    runOnUiThread { read(layouts) }
    val layout = layouts.firstOrNull()?.takeIf { it.lineCount > 1 } ?: return null
    val letters = with(layout.layoutInput.density) { layout.layoutInput.style.fontSize.toPx() }
    val overlaps = layout.getLineBaseline(1) - layout.getLineBaseline(0) + 1 < letters
    return if (overlaps) "'${layout.layoutInput.text.text}' overlaps itself" else null
}

/**
 * The layout that semantics gives is as wide as the text could be, so its
 * `hasVisualOverflow` is true for text that is whole: this measures the lines.
 */
private fun overflows(layout: TextLayoutResult) = layout.didOverflowHeight ||
    (0 until layout.lineCount).any { layout.getLineRight(it) - layout.getLineLeft(it) > layout.size.width + 1 }

private fun scrolls(node: SemanticsNode): Boolean = generateSequence(node) { it.parent }.any {
    it.config.contains(SemanticsProperties.VerticalScrollAxisRange) ||
        it.config.contains(SemanticsProperties.HorizontalScrollAxisRange)
}
