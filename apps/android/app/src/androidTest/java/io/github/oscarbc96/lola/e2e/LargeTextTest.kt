package io.github.oscarbc96.lola.e2e

import android.os.ParcelFileDescriptor
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.text.TextLayoutResult
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.DemoHouse
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.article
import io.github.oscarbc96.lola.await
import io.github.oscarbc96.lola.awaitGone
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Split
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.openTable
import io.github.oscarbc96.lola.screenshot
import io.github.oscarbc96.lola.station.eventually
import io.github.oscarbc96.lola.tap
import io.github.oscarbc96.lola.waitForTables
import io.github.oscarbc96.lola.waitForTag
import kotlinx.coroutines.runBlocking
import org.junit.AfterClass
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Taken by the tests before this one. */
private const val TABLE = 3
private const val SCALE = 1.5f

private const val BEER = 1
private const val SALAD = 7
private const val STEW = 12

/** The smallest a finger hits, in dp. */
private const val FINGER = 48

/**
 * With the text of the system at 1.5: no screen of the order, the table and the
 * bill cuts a word, and what can be tapped is a finger wide and says what it is.
 */
@RunWith(AndroidJUnit4::class)
class LargeTextTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val table = DemoHouse.id(TABLE)

    private fun act(action: Action) = runBlocking {
        val result = DemoHouse.repository.act(action)
        check(result !is ActResult.Refused) { "$action: $result" }
    }

    private fun sent() = eventually("the order is sent") { DemoHouse.repository.core().connection().sending == 0u }

    private fun leave() {
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
    }

    @Test
    fun theOrderTheTableAndTheBillFitLargeText() {
        val problems = buildList {
            compose.waitForTables()
            addAll(wrong("tables"))
            addAll(order())
            addAll(theTable())
            addAll(theBill())
            addAll(theEndOfTheShift())
        }
        assertTrue(problems.joinToString("\n", prefix = "\n"), problems.isEmpty())
    }

    private fun order() = buildList {
        compose.openTable("$TABLE")
        compose.tap("table-add")
        compose.await(article("Canya"))
        addAll(wrong("order"))
        compose.tap("allergies")
        compose.waitForTag("allergy-sheet")
        addAll(wrong("allergies"))
        compose.tap("allergy-GLUTEN", scroll = true)
        compose.tap("allergy-save")
        compose.waitForTag("allergy-bar")
        compose.tap("tab-Carta")
        compose.await(article("Hamburguesa"))
        addAll(wrong("card"))
        compose.tap(article("Hamburguesa"), scroll = true)
        compose.waitForTag("options")
        addAll(wrong("options"))
        compose.tap("sheet-close")
        compose.tap("tab-menu")
        compose.waitForTag("dish-Macarrons")
        addAll(wrong("menu"))
        listOf(BEER, SALAD, STEW).forEach {
            act(Action.DraftAdd(table, DemoHouse.id(it), emptyList(), emptyList(), "ben fet"))
        }
        act(Action.DraftAddSpecial(table, "Pa torrat amb tomàquet", Station.KITCHEN, null, Course.MAINS))
        compose.tap("review")
        compose.waitForTag("review-screen")
        addAll(wrong("review"))
        compose.tap("send")
        sent()
    }

    private fun theTable() = buildList {
        compose.waitForTables()
        compose.openTable("$TABLE")
        compose.waitForTag("table-screen")
        addAll(wrong("table"))
        compose.tap(hasTestTag("unit-row") and hasText("Vedella", substring = true), scroll = true)
        compose.waitForTag("move-sheet")
        addAll(wrong("move"))
        leave()
        compose.awaitGone(hasTestTag("move-sheet"))
        compose.waitForTag("table-screen")
    }

    private fun theBill() = buildList {
        compose.tap("table-bill")
        compose.waitForTag("bill-unpriced")
        addAll(wrong("bill-prices"))
        val core = DemoHouse.repository.core()
        val sitting = requireNotNull(core.table(table)?.sitting)
        core.bill(sitting)!!.lines.filter { it.price == null }
            .forEach { act(Action.SetSpecialPrice(sitting, it.unit, 1250)) }
        compose.waitForTag("bill-part")
        addAll(wrong("bill-equal"))
        compose.onAllNodesWithTag("bill-part").onFirst().performScrollTo()
        compose.tap("bill-mode-items")
        compose.waitForTag("bill-row")
        addAll(wrong("bill-items"))
        compose.tap("bill-share")
        compose.waitForTag("split-2")
        addAll(wrong("bill-share"))
        leave()
        sent()
        val due = core.bill(sitting)!!.due
        act(Action.Pay(sitting, Split.Equal(1u), due, due))
        sent()
        compose.tap("bill-mode-equal")
        compose.tap("bill-close")
        compose.waitForTag("bill-confirm")
        addAll(wrong("bill-close"))
        compose.tap("bill-confirm")
        compose.waitForTables()
    }

    /** With a half-written order the dialog keeps the shift and goes to the tables. */
    private fun theEndOfTheShift() = buildList {
        // The tests before this one leave orders half written, and the dialog counts them all.
        DemoHouse.repository.core().tables().tables.filter { it.draft }.forEach { act(Action.DraftClear(it.id)) }
        act(Action.DraftAdd(table, DemoHouse.id(BEER), emptyList(), emptyList(), ""))
        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("shift-end", scroll = true)
        // The picture first: it says what the dialog held if the words are not there.
        compose.waitForTag("dialog-confirm")
        addAll(wrong("end-shift"))
        assertEquals(1u, DemoHouse.repository.connection.value?.drafts)
        compose.await(hasText(DemoHouse.repository.text("shift-end-drafts", "count" to "1"), substring = true))
        compose.tap("dialog-confirm", scroll = true)
        compose.waitForTables()
        assertNotNull(DemoHouse.repository.connection.value?.staff)
        act(Action.DraftClear(table))
    }

    /** What is wrong on the screen of now, with a picture of it. */
    private fun wrong(screen: String): List<String> {
        compose.waitForIdle()
        compose.screenshot("large-$screen")
        val texts = compose.onAllNodes(any, useUnmergedTree = true).fetchSemanticsNodes().mapNotNull(::cut)
        val touched = compose.onAllNodes(any).fetchSemanticsNodes()
            .filter { it.config.contains(SemanticsActions.OnClick) && !it.config.contains(SemanticsProperties.Disabled) }
            .mapNotNull(::hard)
        return (texts + touched).map { "$screen: $it" }.distinct()
    }

    /** Why the text of the node does not read whole. */
    private fun cut(node: SemanticsNode): String? {
        val layouts = mutableListOf<TextLayoutResult>()
        val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action ?: return null
        compose.runOnUiThread { read(layouts) }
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

    /** Why the node is hard to tap or to know. */
    private fun hard(node: SemanticsNode): String? {
        val tag = node.config.getOrNull(SemanticsProperties.TestTag)
        val words = node.config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text } +
            node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() +
            listOfNotNull(
                node.config.getOrNull(SemanticsProperties.EditableText)?.text,
                node.config.getOrNull(SemanticsActions.OnClick)?.label,
            )
        val density = compose.density.density
        // With the room around it that Material keeps for the finger.
        val width = node.layoutInfo.width / density
        val height = node.layoutInfo.height / density
        return when {
            words.all { it.isBlank() } -> "$tag ${node.boundsInRoot} does not say what it is"
            minOf(width, height) < FINGER - 0.5f -> "$tag $words is $width x $height dp"
            else -> null
        }
    }

    companion object {
        private val any = SemanticsMatcher("any") { true }

        private fun shell(command: String) {
            val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
            ParcelFileDescriptor.AutoCloseInputStream(automation.executeShellCommand(command)).use { it.readBytes() }
        }

        private fun scale(to: Float) {
            shell("settings put system font_scale $to")
            val app = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext
            eventually("the text is at $to") { app.resources.configuration.fontScale == to }
        }

        @BeforeClass
        @JvmStatic
        fun prepare() {
            DemoHouse.prepare()
            scale(SCALE)
        }

        @AfterClass
        @JvmStatic
        fun restore() = scale(1f)
    }
}
