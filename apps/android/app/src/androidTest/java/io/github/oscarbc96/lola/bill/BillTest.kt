package io.github.oscarbc96.lola.bill

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertCountEquals
import io.github.oscarbc96.lola.withKeyboard
import androidx.compose.ui.unit.dp
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.DemoHouse
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.await
import io.github.oscarbc96.lola.awaitCount
import io.github.oscarbc96.lola.awaitGone
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.ItemShare
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Split
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.openTable
import io.github.oscarbc96.lola.screenshot
import io.github.oscarbc96.lola.station.eventually
import io.github.oscarbc96.lola.station.ok
import io.github.oscarbc96.lola.tap
import io.github.oscarbc96.lola.waitForTables
import io.github.oscarbc96.lola.waitForTag
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val CANYA = 1
private const val AIGUA = 3
private const val CROQUETES = 5
private const val CREMA = 8

/**
 * The bill, spec section 8, against the demo house; every test uses its own
 * table. The screenshots carry the names of the screens of the design.
 */
@RunWith(AndroidJUnit4::class)
class BillTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val repository get() = DemoHouse.repository

    private fun act(action: Action) = runBlocking {
        val result = repository.act(action)
        check(result !is ActResult.Refused) { "$action: $result" }
    }

    /** The table of the last bill opened, for what a failure says. */
    private var opened: Int? = null

    private fun await(matcher: SemanticsMatcher) = explained { compose.await(matcher) }

    private fun awaitCount(matcher: SemanticsMatcher, count: Int) =
        explained { compose.awaitCount(matcher, count) }

    /**
     * A wait that fails says what the core holds and what the screen shows: the
     * message, what is picked and what can be tapped. With a screenshot.
     */
    private fun explained(wait: () -> Unit) {
        try {
            wait()
        } catch (failure: Throwable) {
            val shot = "failed-bill-$opened-${System.currentTimeMillis()}"
            runCatching { compose.screenshot(shot) }
            val core = repository.core()
            val bill = runCatching {
                opened?.let { core.table(DemoHouse.id(it))?.sitting }?.let { core.bill(it) }
            }
            val screen = runCatching {
                compose.onAllNodes(SemanticsMatcher("any") { true }, useUnmergedTree = true)
                    .fetchSemanticsNodes()
                    .mapNotNull { node ->
                        val tag = node.config.getOrNull(SemanticsProperties.TestTag)
                        val text = node.config.getOrNull(SemanticsProperties.Text)?.joinToString()
                        val off = node.config.contains(SemanticsProperties.Disabled)
                        listOfNotNull(tag, text, "disabled".takeIf { off })
                            .joinToString(" ").ifEmpty { null }
                    }
            }
            throw AssertionError(
                "${failure.message}\nbill of table $opened: $bill\n" +
                    "connection: ${runCatching { core.connection() }}\n" +
                    "screen ($shot): $screen",
                failure,
            )
        }
    }

    private fun settled() = eventually("the order is saved") { repository.core().connection().sending == 0u }

    /** Other tests share the server: what they left on the table is paid and closed. */
    private fun free(table: Int) {
        // Money is only taken with the server there.
        eventually("the server is there") { repository.core().connection().link == LinkState.ONLINE }
        val core = repository.core()
        val id = DemoHouse.id(table)
        // A draft of a free table would go with the next order; closing drops the others.
        val sitting = core.table(id)?.sitting ?: return act(Action.DraftClear(id))
        core.bill(sitting)!!.lines.filter { it.price == null }
            .forEach { act(Action.SetSpecialPrice(sitting, it.unit, 0)) }
        settled()
        val due = core.bill(sitting)!!.due
        if (due > 0) act(Action.Pay(sitting, Split.Equal(1u), due, due))
        act(Action.CloseSitting(sitting))
        eventually("table $table is free") { core.table(id)?.sitting == null }
        settled()
    }

    private fun send(table: Int) {
        act(Action.SendDraft(DemoHouse.id(table), Release.HOLD))
        settled()
    }

    private fun order(table: Int, vararg articles: Int) {
        compose.waitForTables()
        free(table)
        articles.forEach {
            act(Action.DraftAdd(DemoHouse.id(table), DemoHouse.id(it), emptyList(), emptyList(), ""))
        }
        send(table)
    }

    private fun sitting(table: Int) = requireNotNull(repository.core().table(DemoHouse.id(table))?.sitting)

    private fun openBill(table: Int) {
        opened = table
        compose.waitForTables()
        compose.openTable("$table")
        compose.tap("table-bill")
        compose.waitForTag("bill-screen")
    }

    private fun byItems(table: Int) {
        openBill(table)
        compose.tap("bill-mode-items")
    }

    private fun money(cents: Int) = repository.money(cents.toLong())

    private fun left(cents: Int) =
        await(hasTestTag("bill-left") and hasText(money(cents), substring = true))

    private fun row(name: String) = hasTestTag("bill-row") and hasText(name, substring = true)

    private fun pick(name: String) = compose.tap(row(name), scroll = true)

    /** A payment locks the next tap for a moment, against double taps. */
    private fun unlocked(tag: String) = await(hasTestTag(tag) and isEnabled())

    private fun pay() {
        unlocked("bill-pay")
        compose.tap("bill-pay")
    }

    /**
     * Frames by hand, until [done]. The lock after a tap runs on this clock, so
     * a slow emulator cannot open it between two taps. Only with `autoAdvance` off.
     */
    private fun frames(done: () -> Boolean) {
        repeat(200) {
            if (done()) return
            compose.mainClock.advanceTimeByFrame()
            Thread.sleep(50)
        }
        explained { error("not reached in 200 frames") }
    }

    private fun paidParts() = compose.onAllNodesWithTag("bill-part-paid").fetchSemanticsNodes().size

    private fun people(n: Int) {
        compose.waitForTag("bill-people")
        compose.onNodeWithTag("bill-people").performTextReplacement("$n")
        compose.onNodeWithTag("bill-people").assertTextContains("$n")
    }

    private fun payPart(paid: Int) {
        await(hasTestTag("bill-part") and isEnabled())
        // The keyboard of the people field may still be up and hide the last parts.
        compose.onAllNodesWithTag("bill-part").onFirst().performScrollTo().performClick()
        awaitCount(hasTestTag("bill-part-paid"), paid)
    }

    private fun close(asks: Boolean = true) {
        unlocked("bill-close")
        compose.tap("bill-close")
        if (asks) compose.tap("bill-confirm")
        compose.waitForTables()
    }

    @Test
    fun byItemsToZeroAsksBeforeClosingAndCanBeReopened() {
        order(20, CANYA, CANYA, CREMA)
        byItems(20)
        pick("Canya")
        pick("Crema")
        await(hasTestTag("bill-pay") and hasText(money(770), substring = true))
        compose.screenshot("Seu1")
        pay()
        left(220)
        compose.screenshot("Seu3")
        pick("Canya")
        unlocked("bill-pay")
        compose.screenshot("PerPlats")
        pay()
        left(0)
        unlocked("bill-close")
        compose.screenshot("Seu4")
        compose.tap("bill-close")
        compose.waitForTag("bill-confirm")
        compose.screenshot("Dialeg2")
        compose.tap("bill-confirm")
        compose.waitForTables()
        compose.waitForTag("bill-closed-undo")
        compose.screenshot("bill-closed")
        compose.tap("bill-closed-undo")
        compose.awaitGone(hasTestTag("bill-closed-undo"))
        openBill(20)
        left(0)
        close()
    }

    @Test
    fun equalPartsToZeroAndClose() {
        order(21, CANYA, CREMA, CROQUETES)
        openBill(21)
        people(4)
        awaitCount(hasTestTag("bill-part"), 4)
        compose.onNodeWithTag("bill-people-less").assertWidthIsAtLeast(64.dp)
        compose.onNodeWithTag("bill-people-more").assertWidthIsAtLeast(64.dp)
        // The last part keeps the width of its column.
        val parts = compose.onAllNodesWithTag("bill-part").fetchSemanticsNodes()
        assertEquals(parts.first().size.width, parts.last().size.width)
        compose.screenshot("Iguals1")
        // The keyboard leaves the bottom bar in sight, just over it.
        compose.withKeyboard(compose.activity, "bill-people", "bill-no-receipt", snug = 20.dp)
        payPart(1)
        compose.screenshot("PartsIguals")
        payPart(2)
        compose.screenshot("Iguals2")
        payPart(3)
        payPart(4)
        left(0)
        // What each one paid stays in sight.
        await(hasTestTag("bill-each") and hasText("per persona", substring = true))
        unlocked("bill-close")
        compose.screenshot("Iguals3")
        close()
    }

    @Test
    fun mixedToZeroAndClose() {
        order(22, CANYA, CREMA, CROQUETES, AIGUA)
        byItems(22)
        pick("Canya")
        pick("Crema")
        compose.screenshot("Mixt1")
        pay()
        left(1030)
        compose.tap("bill-mode-equal")
        people(3)
        compose.screenshot("Mixt2")
        payPart(1)
        payPart(2)
        payPart(3)
        left(0)
        unlocked("bill-close")
        compose.screenshot("Mixt3")
        close()
    }

    @Test
    fun aBottleSharedByFour() {
        order(23, AIGUA)
        byItems(23)
        val share = hasTestTag("bill-share") and hasContentDescription("Aigua", substring = true)
        compose.tap(share)
        compose.waitForTag("bill-split")
        compose.screenshot("Seu2")
        compose.tap("split-more")
        compose.onNodeWithTag("split-count").performTextReplacement("9")
        compose.onNodeWithTag("split-count").assertTextContains("9")
        compose.screenshot("bill-split-typed")
        compose.tap("split-more-go")
        await(row("Aigua") and hasText("9", substring = true))
        compose.tap(share)
        compose.tap("split-4")
        // A shared row shows what a part of it costs.
        await(row("Aigua") and hasText(money(45), substring = true))
        pick("Aigua")
        await(row("Aigua") and hasText("1 de 4 parts", substring = true))
        pick("Aigua")
        pick("Aigua")
        pick("Aigua")
        pick("Aigua")
        for (paid in 1..4) {
            pick("Aigua")
            pay()
            left(180 - 45 * paid)
        }
        close()
    }

    @Test
    fun aPaymentCanBeUndone() {
        order(24, CANYA, CREMA)
        byItems(24)
        pick("Canya")
        pay()
        left(550)
        unlocked("bill-payment-undo")
        compose.tap("bill-payment-undo", scroll = true)
        left(770)
        compose.tap("bill-mode-equal")
        people(2)
        payPart(1)
        left(385)
        unlocked("bill-part-paid")
        compose.tap("bill-part-paid")
        left(770)
    }

    @Test
    fun aSpecialOrderWithoutPriceBlocksPayment() {
        compose.waitForTables()
        free(25)
        repeat(2) {
            act(Action.DraftAddSpecial(DemoHouse.id(25), "Arròs negre", Station.KITCHEN, null, Course.MAINS))
        }
        act(Action.DraftAdd(DemoHouse.id(25), DemoHouse.id(CANYA), emptyList(), emptyList(), ""))
        send(25)
        openBill(25)
        compose.waitForTag("bill-unpriced")
        compose.onAllNodesWithTag("bill-pay").assertCountEquals(0)
        compose.onAllNodesWithTag("bill-part").assertCountEquals(0)
        compose.onAllNodesWithTag("bill-close").assertCountEquals(0)
        compose.onNodeWithTag("bill-price-go").assertIsNotEnabled()
        // Two of the same dish: one price for both.
        compose.onAllNodesWithTag("bill-price").assertCountEquals(1)
        await(hasText("Especial, preu de cada un"))
        compose.screenshot("PreuPendent")
        compose.withKeyboard(compose.activity, "bill-price", "bill-no-receipt", snug = 20.dp)
        compose.onNodeWithTag("bill-price").performTextReplacement("12")
        compose.tap("bill-price-go")
        compose.waitForTag("bill-mode-items")
        left(2620)
    }

    @Test
    fun closingWithAHalfWrittenOrderAsksAndDropsIt() {
        order(19, CANYA)
        val id = DemoHouse.id(19)
        act(Action.DraftAdd(id, DemoHouse.id(CREMA), emptyList(), emptyList(), ""))
        openBill(19)
        people(1)
        payPart(1)
        unlocked("bill-close")
        compose.tap("bill-close")
        compose.waitForTag("bill-confirm")
        await(hasText("Hi ha articles a mitges que no s'han enviat.", substring = true))
        await(hasText("Encara falta servir", substring = true))
        compose.screenshot("bill-close-unsent")
        compose.onNodeWithText(repository.text("back")).performClick()
        compose.awaitGone(hasTestTag("bill-confirm"))
        assertEquals(1, repository.core().draft(id)?.lines?.size)
        close()
        eventually("the draft is gone") { repository.core().draft(id)?.lines.orEmpty().isEmpty() }
    }

    @Test
    fun whenTwoPhonesPayTheSameTheSecondSeesItIsPaid() {
        order(26, CANYA, CREMA)
        byItems(26)
        pick("Canya")
        val sitting = sitting(26)
        DemoHouse.bar().use { bar ->
            eventually("the bar is on") { bar.connection().link == LinkState.ONLINE }
            eventually("the bar has the bill") { bar.bill(sitting)?.lines?.size == 2 }
            val canya = bar.bill(sitting)!!.lines.first { it.name == "Canya" }.unit
            bar.ok(Action.Pay(sitting, Split.Items(listOf(ItemShare(canya, 1u, 1u))), 220L, 770L))
            await(hasTestTag("bill-message") and hasText("Ja cobrada", substring = true))
        }
        left(550)
        compose.screenshot("bill-already-paid")
        assertEquals(1, repository.core().bill(sitting)!!.payments.size)
    }

    /** Writes a lemonade and, before it is sent, the bar charges the table. */
    private fun leftUnsent(table: Int) {
        order(table, CANYA)
        val id = DemoHouse.id(table)
        val sitting = sitting(table)
        act(Action.DraftAdd(id, DemoHouse.id(CANYA), emptyList(), emptyList(), ""))
        DemoHouse.bar().use { bar ->
            eventually("the bar is on") { bar.connection().link == LinkState.ONLINE }
            eventually("the bar has the order") { bar.bill(sitting)?.lines?.size == 1 }
            bar.ok(Action.Charge(sitting))
            eventually("the charge is saved") { bar.connection().sending == 0u }
        }
        eventually("table $table is free") { repository.core().table(id)?.sitting == null }
        compose.waitForTables()
        compose.openTable("$table")
        compose.tap("send")
        compose.waitForTag("order-send-anyway")
    }

    @Test
    fun anOrderForPeopleWhoLeftAsksBeforeItIsSent() {
        val id = DemoHouse.id(35)
        leftUnsent(35)
        await(hasText("s'ha tancat des que has començat", substring = true))
        compose.screenshot("order-table-changed")
        assertEquals(1, repository.core().draft(id)?.lines?.size)
        compose.tap("order-discard")
        compose.awaitGone(hasTestTag("order-discard"))
        eventually("the draft is gone") { repository.core().draft(id)?.lines.orEmpty().isEmpty() }
        assertEquals(null, repository.core().table(id)?.sitting)
    }

    @Test
    fun anOrderSentAnywayGoesToTheTable() {
        val id = DemoHouse.id(2)
        leftUnsent(2)
        compose.tap("order-send-anyway")
        compose.waitForTables()
        eventually("the order is at the table") { repository.core().table(id)?.sitting != null }
        assertEquals(0, repository.core().draft(id)?.lines.orEmpty().size)
        free(2)
    }

    @Test
    fun theScreenSaysNoReceiptOrInvoiceIsIssued() {
        order(27, CANYA)
        openBill(27)
        val says = hasTestTag("bill-no-receipt") and hasText("no emet tiquets ni factures", substring = true)
        await(says)
        compose.tap("bill-mode-items")
        await(says)
    }

    @Test
    fun aPickThatCostsNothingCannotBePaid() {
        compose.waitForTables()
        free(28)
        act(Action.DraftAddSpecial(DemoHouse.id(28), "Pa de la casa", Station.KITCHEN, 0, Course.MAINS))
        act(Action.DraftAdd(DemoHouse.id(28), DemoHouse.id(CANYA), emptyList(), emptyList(), ""))
        send(28)
        byItems(28)
        pick("Pa de la casa")
        compose.onNodeWithTag("bill-pay").assertIsNotEnabled()
        pick("Canya")
        pay()
        left(0)
        close()
    }

    @Test
    fun theSecondTapOfADoubleTapDoesNothing() {
        order(30, CANYA, CREMA)
        openBill(30)
        compose.waitForTag("bill-part")
        compose.mainClock.autoAdvance = false
        compose.onAllNodesWithTag("bill-part").onFirst().performClick()
        frames { paidParts() == 1 }
        // Longer than the lock in real time: only the screen's clock counts.
        Thread.sleep(1_000)
        compose.onNodeWithTag("bill-part-paid").performClick()
        var after = 0
        frames { ++after > 5 }
        compose.mainClock.autoAdvance = true
        settled()
        assertEquals(1, repository.core().bill(sitting(30))!!.payments.size)
    }

    @Test
    fun theSecondTapOfTheLastPaymentDoesNotCloseTheTable() {
        order(33, CANYA)
        openBill(33)
        people(1)
        await(hasTestTag("bill-part") and isEnabled())
        val part = compose.onAllNodesWithTag("bill-part").onFirst().performScrollTo()
        compose.mainClock.autoAdvance = false
        part.performClick()
        frames { paidParts() == 1 }
        compose.onNodeWithTag("bill-close").assertIsNotEnabled()
        compose.mainClock.autoAdvance = true
        close()
    }

    @Test
    fun anEmptyNumberOfPeopleChargesNothing() {
        order(31, CANYA)
        openBill(31)
        compose.waitForTag("bill-part")
        compose.onNodeWithTag("bill-people").performTextReplacement("")
        awaitCount(hasTestTag("bill-part"), 0)
    }

    @Test
    fun aSpecialPriceCanBeCorrected() {
        compose.waitForTables()
        free(32)
        repeat(2) {
            act(Action.DraftAddSpecial(DemoHouse.id(32), "Pa torrat", Station.KITCHEN, 12000, Course.MAINS))
        }
        send(32)
        byItems(32)
        compose.tap("bill-reprice", scroll = true)
        compose.waitForTag("bill-reprice-sheet")
        // Both units change: the sheet says how many.
        await(hasText("2 × Pa torrat") and hasAnyAncestor(hasTestTag("bill-reprice-sheet")))
        compose.onNodeWithTag("bill-reprice-price").performTextReplacement("12")
        compose.tap("bill-reprice-go")
        left(2400)
    }

    @Test
    fun aPriceUnderWhatIsPaidSaysWhyItIsRefused() {
        compose.waitForTables()
        free(18)
        act(Action.DraftAddSpecial(DemoHouse.id(18), "Pa torrat", Station.KITCHEN, 1200, Course.MAINS))
        act(Action.SendDraft(DemoHouse.id(18), Release.HOLD))
        settled()
        byItems(18)
        // Half of it is paid in equal parts.
        act(Action.Pay(sitting(18), Split.Equal(2u), 600, 1200))
        compose.tap("bill-reprice", scroll = true)
        compose.waitForTag("bill-reprice-sheet")
        compose.onNodeWithTag("bill-reprice-price").performTextReplacement("2")
        compose.tap("bill-reprice-go")
        await(hasTestTag("bill-message") and hasText("ja s'ha cobrat", substring = true))
    }

    /** Two of the same show the price of the next one, also once the table owes nothing. */
    @Test
    fun aRowWithNothingLeftToPayKeepsThePriceOfOne() {
        order(17, CANYA, CANYA)
        byItems(17)
        await(row("Canya") and hasText(money(220)))
        act(Action.Pay(sitting(17), Split.Equal(1u), 440, 440))
        left(0)
        await(row("Canya") and hasText(money(220)))
    }

    /** Leaves a canya unpaid on table 29 for [BillWithoutServerTest]. */
    @Test
    fun leavingHalfwayAndADishCancelledUnderTheFingerChargeNothing() {
        order(29, CANYA, CREMA)
        byItems(29)
        pick("Crema")
        compose.tap("back")
        compose.waitForTag("table-screen")
        compose.tap("table-bill")
        compose.tap("bill-mode-items")
        pick("Crema")
        val sitting = sitting(29)
        val crema = repository.core().bill(sitting)!!.lines.first { it.name == "Crema catalana" }.unit
        act(Action.CancelUnit(sitting, crema))
        left(220)
        compose.onNodeWithTag("bill-pay").assertIsNotEnabled()
        assertEquals(0, repository.core().bill(sitting)!!.payments.size)
    }
}
