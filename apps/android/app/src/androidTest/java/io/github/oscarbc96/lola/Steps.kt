package io.github.oscarbc96.lola

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.longClick
import org.junit.Assert.assertTrue

/** One tap, once what it taps is there. */
@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.tap(matcher: SemanticsMatcher, scroll: Boolean = false) {
    waitUntilAtLeastOneExists(matcher, PATIENCE)
    val node = onNode(matcher)
    if (scroll) node.performScrollTo()
    node.performClick()
}

internal fun ComposeTestRule.tap(tag: String, scroll: Boolean = false) = tap(hasTestTag(tag), scroll)

/** Sets the text of a field without waiting for any keyboard, and checks it is there. */
internal fun ComposeTestRule.type(tag: String, text: String) {
    waitForTag(tag)
    onNode(hasTestTag(tag)).performTextReplacement(text)
    waitForIdle()
    val shown = onNode(hasTestTag(tag)).fetchSemanticsNode().config[SemanticsProperties.EditableText].text
    // A secret field shows one dot for each character.
    assertTrue("$tag shows '$shown'", shown == text || shown == "\u2022".repeat(text.length))
}

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.await(matcher: SemanticsMatcher) =
    waitUntilAtLeastOneExists(matcher, PATIENCE)

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.awaitGone(matcher: SemanticsMatcher) =
    waitUntilDoesNotExist(matcher, PATIENCE)

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.awaitCount(matcher: SemanticsMatcher, count: Int) =
    waitUntilNodeCount(matcher, count, PATIENCE)

internal fun tile(table: String) = hasTestTag("table-tile") and hasText(table)

internal fun article(name: String) = hasTestTag("article-tile") and hasText(name)

internal fun ComposeTestRule.openTable(name: String) = tap(tile(name), scroll = true)

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.longPress(matcher: SemanticsMatcher) {
    waitUntilAtLeastOneExists(matcher, PATIENCE)
    onNode(matcher).performTouchInput { longClick() }
}
