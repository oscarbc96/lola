package io.github.oscarbc96.lola.station

import android.view.View
import android.view.ViewGroup
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasAnySibling
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.text.TextLayoutResult
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Split
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.screenshot
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The kitchen and the bar on a tablet. Needs a demo house just started and the
 * code of an administration device in `lolaCode`; each test uses its own tables.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class StationTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun wait(matcher: SemanticsMatcher) = compose.waitUntilAtLeastOneExists(matcher, 60_000)

    private fun gone(matcher: SemanticsMatcher) = compose.waitUntilDoesNotExist(matcher, 60_000)

    private fun open(role: Role) {
        Devices.waiter
        Devices.app(role)
        wait(hasTestTag("station-screen"))
    }

    private fun tap(matcher: SemanticsMatcher) {
        compose.onNode(matcher).performScrollTo().performClick()
        compose.waitForIdle()
    }

    /** Waiting through the rule keeps the screen's coroutines running. */
    private fun eventually(what: String, check: () -> Boolean) =
        compose.waitUntil(what, 60_000, check)

    private fun ticket(table: String) = hasTestTag("ticket-$table")

    private fun line(table: String, name: String) =
        hasTestTag("line") and hasText(name, substring = true) and hasAnyAncestor(ticket(table))

    private fun state(table: String, article: String): UnitState? {
        val view = Devices.waiter.table(table) ?: return null
        return (view.now + view.sections.flatMap { it.units }).firstOrNull { it.name == article }?.state
    }

    /** The color a text is painted with. */
    private fun colorOf(node: SemanticsNode): Color? {
        val read = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action ?: return null
        val layouts = mutableListOf<TextLayoutResult>()
        compose.runOnUiThread { read(layouts) }
        return layouts.firstOrNull()?.layoutInput?.style?.color
    }

    @Test
    fun threeTapsCookFinishAndUndo() {
        open(Role.KITCHEN)
        Devices.waiter.order(id(5), STEAK)
        wait(line("5", "Entrecot"))

        tap(line("5", "Entrecot"))
        eventually("cooking") { state(id(5), "Entrecot") == UnitState.PREPARING }
        wait(line("5", "Entrecot") and hasText("Preparant", substring = true))

        tap(line("5", "Entrecot"))
        eventually("ready") { state(id(5), "Entrecot") == UnitState.READY }
        // Ready tables move to "prepared, to be taken".
        wait(hasTestTag("ready-5"))
        gone(ticket("5"))

        tap(hasTestTag("ready-undo-5"))
        eventually("back") { state(id(5), "Entrecot") == UnitState.TO_PREPARE }
        wait(line("5", "Entrecot"))
    }

    @Test
    fun oldestFirstCountingFromTheMarch() {
        open(Role.KITCHEN)
        Devices.waiter.order(id(6), STEAK, release = Release.HOLD)
        Devices.waiter.order(id(7), STEAK)
        wait(ticket("7"))
        val view = Devices.waiter.table(id(6))!!
        Devices.waiter.ok(Action.March(view.sitting!!, view.sections.first().id))
        wait(ticket("6"))

        val first = compose.onNode(ticket("7")).fetchSemanticsNode().positionInRoot
        val second = compose.onNode(ticket("6")).fetchSemanticsNode().positionInRoot
        // In reading order: the row above, or further left in the same row.
        assertTrue("7 at $first, 6 at $second", first.y < second.y || first.y == second.y && first.x < second.x)
    }

    @Test
    fun aWaitingSectionIsGreyAndSaysNotToPrepare() {
        open(Role.KITCHEN)
        Devices.waiter.order(id(8), CROQUETTES, STEAK)
        wait(ticket("8"))
        wait(hasTestTag("waiting") and hasAnyAncestor(ticket("8")))
        val waiting = compose.onAllNodes(hasAnyAncestor(hasTestTag("waiting")) and hasAnyAncestor(ticket("8")))
            .fetchSemanticsNodes().mapNotNull(::colorOf)
        assertTrue("$waiting", waiting.isNotEmpty() && waiting.all { it == Color(0xFFA3B3AB) })
        val now = compose.onAllNodes(hasText("Croquetes") and hasAnyAncestor(ticket("8")), useUnmergedTree = true)
            .fetchSemanticsNodes().mapNotNull(::colorOf)
        assertTrue("$now", now.isNotEmpty() && now.none { it == Color(0xFFA3B3AB) })
        wait(hasText("No preparis", substring = true) and hasAnyAncestor(ticket("8")))

        // A table with nothing out yet is listed apart.
        Devices.waiter.order(id(9), STEAK, release = Release.HOLD)
        wait(hasTestTag("upcoming-9"))
        compose.onNodeWithTag("upcoming-9").performScrollTo()
        compose.screenshot("12-kitchen-waiting")
    }

    @Test
    fun aDishSaysTheAllergenOfItsOption() {
        open(Role.KITCHEN)
        Devices.clearKitchen()
        listOf("Ou ferrat", "Bacó").forEach { extra ->
            Devices.waiter.ok(Action.DraftAdd(id(20), BURGER, listOf("Al punt", extra), emptyList(), ""))
        }
        Devices.waiter.order(id(20), release = Release.ALL)
        wait(ticket("20"))
        val view = Devices.waiter.table(id(20))!!
        Devices.waiter.ok(Action.SetTableAllergies(view.sitting!!, listOf(Allergen.EGGS), "", view.shownAllergies))
        val dish = hasAnyAncestor(ticket("20"))
        wait(dish and hasText("Ou ferrat", substring = true) and hasText("Conté ous", substring = true))
        wait(dish and hasText("Bacó", substring = true) and hasText("Traces d'ous", substring = true))
        compose.screenshot("11-kitchen-option")
    }

    @Test
    fun aNoticeStaysUntilSeenAndAllergiesShow() {
        open(Role.KITCHEN)
        Devices.clearKitchen()
        Devices.waiter.order(id(10), CAKE, STEAK, release = Release.ALL)
        wait(ticket("10"))
        val view = Devices.waiter.table(id(10))!!
        Devices.waiter.ok(Action.SetTableAllergies(view.sitting!!, listOf(Allergen.GLUTEN), "menú 2", view.shownAllergies))
        wait(hasTestTag("notice"))
        val band = hasTestTag("allergy") and hasAnyAncestor(ticket("10"))
        wait(band and hasText("gluten", substring = true) and hasText("menú 2", substring = true))
        // The band heads its ticket, above everything there is to prepare.
        val top = compose.onNode(band).fetchSemanticsNode().positionInRoot.y
        assertTrue(top < compose.onNode(line("10", "Pastís")).fetchSemanticsNode().positionInRoot.y)
        assertTrue(top < compose.onNode(line("10", "Entrecot")).fetchSemanticsNode().positionInRoot.y)
        compose.onNode(line("10", "Pastís")).assertTextContains("Conté gluten", substring = true)
        // In sight on a landscape tablet without scrolling to it.
        compose.onNode(band).assertIsDisplayed()
        compose.screenshot("11-kitchen")

        // Other tests share the server and may leave notices of their own.
        val allergy = "Taula 10: al·lèrgia"
        tap(hasText("Vist") and hasAnySibling(hasText(allergy, substring = true)))
        gone(hasText(allergy, substring = true))
    }

    @Test
    fun theRoleCanBeChangedFromTheStation() {
        open(Role.KITCHEN)
        wait(hasTestTag("open-roles"))
        compose.screenshot("25-station-change-role")
        compose.onNodeWithTag("open-roles").performClick()
        compose.waitForIdle()
        wait(hasTestTag("role-BAR"))
        tap(hasTestTag("back"))
        wait(hasTestTag("station-screen"))
    }

    @Test
    fun theUpdateNoticeIsDarkUnderAStation() {
        open(Role.KITCHEN)
        wait(hasTestTag("update-notice"))
        val pixels = compose.onNodeWithTag("update-notice").captureToImage().toPixelMap()
        assertTrue("a light notice under a dark station", pixels[1, 1].luminance() < 0.5f)
    }

    @Test
    fun theUpdateNoticeStaysOutOfTheBarOrder() {
        Devices.barTable()
        open(Role.BAR)
        wait(hasTestTag("update-notice"))
        tap(hasTestTag("bar-order-open"))
        wait(hasTestTag("bar-order"))
        gone(hasTestTag("update-notice"))

        tap(hasTestTag("bar-order-close"))
        wait(hasTestTag("update-notice"))
    }

    @Test
    fun theScreenStaysOn() {
        open(Role.KITCHEN)
        fun View.keepsOn(): Boolean =
            keepScreenOn || this is ViewGroup && (0 until childCount).any { getChildAt(it).keepsOn() }
        compose.waitUntil(60_000) {
            compose.runOnUiThread { compose.activity.window.decorView.keepsOn() }
        }
    }

    @Test
    fun soldOutReachesAWaiter() {
        open(Role.KITCHEN)
        fun availability(article: String) =
            Devices.waiter.soldOut().items.single { it.article == article }.availability

        tap(hasTestTag("sold-out-open"))
        wait(hasTestTag("sold-out-screen"))
        compose.screenshot("13-sold-out")
        tap(hasTestTag("article-$CROQUETTES"))
        wait(hasTestTag("sold-out-confirm"))
        compose.screenshot("14-sold-out-confirm")
        compose.onNodeWithTag("sold-out-gone").performClick()
        compose.waitForIdle()
        eventually("the waiter sees it") { availability(CROQUETTES) is Availability.SoldOut }

        tap(hasTestTag("article-$STEAK"))
        wait(hasTestTag("sold-out-confirm"))
        compose.onNodeWithTag("left-3").performClick()
        compose.waitForIdle()
        eventually("three left") { availability(STEAK) == Availability.Left(3u) }

        tap(hasTestTag("sold-out-done"))
        wait(hasTestTag("restock-$CROQUETTES"))
        tap(hasTestTag("restock-$CROQUETTES"))
        eventually("back again") { availability(CROQUETTES) is Availability.Available }

        // Three steaks would run out under the tests that follow.
        tap(hasTestTag("restock-$STEAK"))
        eventually("steak back") { availability(STEAK) == Availability.Available }
    }

    @Test
    fun theBarTapsOnceAndChargesWhatIsPending() {
        Devices.barTable()
        open(Role.BAR)
        Devices.waiter.order(id(11), BEER)
        wait(line("11", "Canya"))
        compose.screenshot("15-bar")
        tap(line("11", "Canya"))
        eventually("one tap") { state(id(11), "Canya") == UnitState.READY }

        wait(hasTestTag("pending-11"))
        tap(hasTestTag("pending-11"))
        tap(hasTestTag("pending-close"))
        // A drink not taken to the table yet asks first.
        wait(hasTestTag("pending-confirm"))
        compose.onNodeWithTag("pending-confirm").performClick()
        compose.waitForIdle()
        eventually("closed") { Devices.waiter.table(id(11))!!.sitting == null }
        gone(hasTestTag("pending-11"))
    }

    @Test
    fun theBarTakesAnOrderForTheBarTable() {
        Devices.barTable()
        open(Role.BAR)
        tap(hasTestTag("bar-order-open"))
        wait(hasTestTag("bar-order"))
        tap(hasTestTag("bar-article-$BEER"))
        wait(hasTestTag("bar-draft-line"))
        compose.screenshot("16-bar-order")
        compose.onNodeWithTag("bar-order-send").performClick()
        compose.waitForIdle()
        eventually("ordered") { state(BAR_TABLE, "Canya") == UnitState.TO_PREPARE }
        wait(ticket("Barra"))
        compose.onAllNodesWithTag("line")
        assertTrue(Devices.waiter.station(Station.BAR).tickets.any { it.tableName == "Barra" })
    }

    @Test
    fun undoingAChargeTakesBackOnlyItsPayment() {
        open(Role.BAR)
        Devices.waiter.order(id(12), BEER, BEER)
        val sitting = Devices.waiter.table(id(12))!!.sitting!!
        // One part paid before.
        Devices.waiter.ok(Action.Pay(sitting, Split.Equal(2u), 500L, 1000L))
        fun pending() = Devices.waiter.pending().tables.singleOrNull { it.tableName == "12" }
        eventually("part paid") { pending()?.paid == 500L }

        wait(hasTestTag("pending-12"))
        tap(hasTestTag("pending-12"))
        wait(hasTestTag("pending-close"))
        compose.onNodeWithTag("pending-close").performScrollTo()
        compose.screenshot("17-bar-pending")
        tap(hasTestTag("pending-close"))
        wait(hasTestTag("pending-confirm"))
        compose.onNodeWithTag("pending-confirm").performClick()
        compose.waitForIdle()
        eventually("closed") { Devices.waiter.table(id(12))!!.sitting == null }
        wait(hasTestTag("pending-undo"))
        compose.onNodeWithTag("pending-undo").performScrollTo()
        compose.screenshot("18-bar-undo")

        // Without the server nothing is taken back, and it can be tried again.
        network(false)
        try {
            wait(hasTestTag("banner"))
            tap(hasTestTag("pending-undo"))
            compose.waitForIdle()
            compose.onNodeWithTag("pending-undo").assertExists()
        } finally {
            network(true)
        }
        gone(hasTestTag("banner"))
        eventually("the waiter is back") { Devices.waiter.connection().link == LinkState.ONLINE }
        assertEquals(null, Devices.waiter.table(id(12))!!.sitting)

        tap(hasTestTag("pending-undo"))
        eventually("open with the first part") { pending()?.let { it.paid == 500L && it.due == 500L } == true }
    }

    @Test
    fun aCookingLineMarchedMovedAndCancelledTicketsShow() {
        open(Role.KITCHEN)
        Devices.waiter.order(id(13), STEAK)
        wait(line("13", "Entrecot"))
        tap(line("13", "Entrecot"))
        wait(line("13", "Entrecot") and hasText("Preparant", substring = true))

        Devices.waiter.order(id(14), STEAK, CAKE, release = Release.ALL)
        wait(ticket("14"))
        val table = Devices.waiter.table(id(14))!!
        val units = table.now + table.sections.flatMap { it.units }
        Devices.waiter.ok(Action.CancelUnit(table.sitting!!, units.first { it.name == "Pastís" }.unit))
        wait(hasText("Vist, anul·lat") and hasAnyAncestor(ticket("14")))

        Devices.waiter.order(id(15), CROQUETTES, STEAK)
        val moving = Devices.waiter.table(id(15))!!
        val croquettes = (moving.now + moving.sections.flatMap { it.units }).first { it.name == "Croquetes" }
        Devices.waiter.ok(Action.MoveUnit(moving.sitting!!, croquettes.unit, moving.sections.last().id))

        Devices.waiter.order(id(16), STEAK, release = Release.HOLD)
        val held = Devices.waiter.table(id(16))!!
        Devices.waiter.ok(Action.March(held.sitting!!, held.sections.first().id))
        wait(hasText("Marxen", substring = true) and hasAnyAncestor(ticket("16")))
        wait(hasText("passa de primers", substring = true))
        compose.onNode(ticket("13")).performScrollTo()
        compose.screenshot("19-kitchen-states")
        compose.onNode(ticket("16")).performScrollTo()
        compose.screenshot("20-kitchen-marched")

        tap(hasText("Vist, anul·lat") and hasAnyAncestor(ticket("14")))
        gone(hasText("Vist, anul·lat"))
    }

    @Test
    fun fewLeftDoesNotLookSoldOut() {
        open(Role.KITCHEN)
        Devices.waiter.ok(Action.SetSoldOut(CAKE, Availability.Left(3u)))
        Devices.waiter.ok(Action.SetSoldOut(CROQUETTES, Availability.SoldOut))
        wait(hasTestTag("restock-$CROQUETTES"))
        compose.screenshot("21-station-few-left")
        tap(hasTestTag("sold-out-open"))
        wait(hasTestTag("sold-out-screen"))
        compose.screenshot("22-sold-out-states")
        Devices.waiter.ok(Action.SetSoldOut(CAKE, Availability.Available))
        Devices.waiter.ok(Action.SetSoldOut(CROQUETTES, Availability.Available))
        eventually("restocked") { Devices.waiter.connection().sending == 0u }
    }

    @Test
    fun lateOrdersSayWhenAndAnOldReadyCardTurnsAmber() {
        open(Role.KITCHEN)
        Devices.waiter.order(id(17), CAKE)
        wait(ticket("17"))
        tap(hasText("Tot preparat") and hasAnyAncestor(ticket("17")))
        wait(hasTestTag("ready-17"))
        val ready = System.currentTimeMillis()

        // An order taken without the server, sent more than two minutes later.
        network(false)
        try {
            eventually("offline") { Devices.waiter.connection().link != LinkState.ONLINE }
            Devices.waiter.ok(Action.DraftAdd(id(18), STEAK, emptyList(), emptyList(), ""))
            Devices.waiter.ok(Action.SendDraft(id(18), Release.ALL))
            Thread.sleep(130_000)
        } finally {
            network(true)
        }
        wait(hasTestTag("late") and hasAnyAncestor(ticket("18")))

        Thread.sleep((ready + 260_000 - System.currentTimeMillis()).coerceAtLeast(0))
        compose.waitUntilAtLeastOneExists(hasTestTag("stale-17"), 60_000)
        compose.onNodeWithTag("stale-17").performScrollTo()
        compose.screenshot("23-ready-and-late")
    }
}
