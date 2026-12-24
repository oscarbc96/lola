package io.github.oscarbc96.lola.station

import android.view.View
import android.view.ViewGroup
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.screenshot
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

    private fun tap(matcher: SemanticsMatcher) =
        compose.onNode(matcher).performScrollTo().performClick()

    private fun ticket(table: String) = hasTestTag("ticket-$table")

    private fun line(table: String, name: String) =
        hasTestTag("line") and hasText(name, substring = true) and hasAnyAncestor(ticket(table))

    private fun state(table: String, article: String): UnitState? {
        val view = Devices.waiter.table(table) ?: return null
        return (view.now + view.sections.flatMap { it.units }).firstOrNull { it.name == article }?.state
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
        compose.onNode(hasTestTag("waiting") and hasAnyAncestor(ticket("8")))
            .assertExists()
        wait(hasText("No preparis", substring = true) and hasAnyAncestor(ticket("8")))

        // A table with nothing out yet is listed apart.
        Devices.waiter.order(id(9), STEAK, release = Release.HOLD)
        wait(hasTestTag("upcoming-9"))
        compose.onNodeWithTag("upcoming-9").performScrollTo()
        compose.screenshot("12-kitchen-waiting")
    }

    @Test
    fun aNoticeStaysUntilSeenAndAllergiesShow() {
        open(Role.KITCHEN)
        Devices.waiter.order(id(10), CAKE, STEAK, release = Release.ALL)
        wait(ticket("10"))
        val view = Devices.waiter.table(id(10))!!
        Devices.waiter.ok(Action.SetTableAllergies(view.sitting!!, listOf(Allergen.GLUTEN)))
        wait(hasTestTag("notice"))
        wait(hasTestTag("allergy") and hasAnyAncestor(ticket("10")))
        compose.onNode(line("10", "Pastís")).assertTextContains("Conté gluten", substring = true)
        compose.screenshot("11-kitchen")

        compose.onNodeWithText("Vist").performScrollTo().performClick()
        gone(hasTestTag("notice"))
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
        eventually("the waiter sees it") { availability(CROQUETTES) is Availability.SoldOut }

        tap(hasTestTag("article-$STEAK"))
        wait(hasTestTag("sold-out-confirm"))
        compose.onNodeWithTag("left-3").performClick()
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
        eventually("closed") { Devices.waiter.table(id(11))!!.sitting == null }
        gone(hasTestTag("pending-11"))
    }

    @Test
    fun theBarTakesAnOrderForTheBarTable() {
        open(Role.BAR)
        tap(hasTestTag("bar-order-open"))
        wait(hasTestTag("bar-order"))
        tap(hasTestTag("bar-article-$BEER"))
        wait(hasTestTag("bar-draft-line"))
        compose.screenshot("16-bar-order")
        compose.onNodeWithTag("bar-order-send").performClick()
        eventually("ordered") { state(BAR_TABLE, "Canya") == UnitState.TO_PREPARE }
        wait(ticket("Barra"))
        compose.onAllNodesWithTag("line")
        assertTrue(Devices.waiter.station(Station.BAR).tickets.any { it.tableName == "Barra" })
    }
}
