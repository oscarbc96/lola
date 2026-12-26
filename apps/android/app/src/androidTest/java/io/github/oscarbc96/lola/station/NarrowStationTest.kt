package io.github.oscarbc96.lola.station

import android.content.res.Configuration
import android.os.ParcelFileDescriptor
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.DemoHouse
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.cut
import io.github.oscarbc96.lola.crowded
import io.github.oscarbc96.lola.screenshot
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.ExternalResource
import org.junit.runner.RunWith
import org.junit.runners.Parameterized

private const val WIDTH = 411
private const val HEIGHT = 890

/** The smallest width of the tablet the station tests run on. */
private const val TABLET = 800

/** The station screens are the narrow ones under this width. */
private const val NARROW_UNDER = 600

/** The width of an article of the bar order on a tablet: no less on a phone. */
private val TILE = 200.dp

/** What the test devices charge for an article, in cents. */
private const val PRICE = 500L

private fun shell(command: String) {
    val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
    ParcelFileDescriptor.AutoCloseInputStream(automation.executeShellCommand(command)).use { it.readBytes() }
}

/** Sets the screen of the device, in pixels at 320 dpi, and the size of its text. */
private fun screen(width: Int, height: Int, rotation: Int, scale: Float, ready: (Configuration) -> Boolean) {
    shell("wm size ${width}x$height")
    shell("wm density 320")
    shell("wm user-rotation lock $rotation")
    shell("settings put system font_scale $scale")
    val app = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext
    eventually("the screen is ${width}x$height with text at $scale") {
        val now = app.resources.configuration
        now.fontScale == scale && ready(now)
    }
}

/**
 * The kitchen and the bar on a phone held upright, 411 x 890 dp, in Catalan.
 * Runs after the tablet tests, with their demo house, and gives the tablet back.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(Parameterized::class)
class NarrowStationTest(private val scale: Float) {
    @get:Rule(order = 0)
    val phone = object : ExternalResource() {
        override fun before() = screen(WIDTH * 2, HEIGHT * 2, 0, scale) { it.screenWidthDp == WIDTH }

        // The smallest width: the tablet turns sideways again only once an app
        // is on top, and until then it stays upright.
        override fun after() = screen(1600, 2560, 1, 1f) { it.smallestScreenWidthDp == TABLET }
    }

    // A table for each size of text: at the same one, the ticket would still hold
    // the lines of the run before, and each dish would be there twice.
    private val kitchenTable = if (scale == 1f) 21 else 23
    private val barTable = kitchenTable + 1

    @get:Rule(order = 1)
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theKitchenOnAPhone() {
        open(Role.KITCHEN, Station.KITCHEN, CROQUETTES)
        Devices.waiter.order(id(kitchenTable), STEAK, CROQUETTES, release = Release.ALL)
        val lines = listOf("Entrecot", "Croquetes")
        usable(Station.KITCHEN, kitchenTable, lines, UnitState.PREPARING, CROQUETTES, Role.BAR)
    }

    @Test
    fun theBarOnAPhone() {
        Devices.barTable()
        open(Role.BAR, Station.BAR, BEER)
        Devices.waiter.order(id(barTable), BEER)
        usable(Station.BAR, barTable, listOf("Canya"), UnitState.READY, BEER, Role.KITCHEN)
    }

    @Test
    fun theBarOrderOnAPhone() {
        Devices.barTable()
        open(Role.BAR, Station.BAR, BEER)
        val repository = DemoHouse.repository
        runBlocking { repository.act(Action.DraftClear(BAR_TABLE)) }
        val article = hasTestTag("bar-article-$BEER")
        tap(hasTestTag("bar-order-open"))
        wait(article)
        compose.onNode(article).performScrollTo()
        whole(article)
        val wide = compose.onNode(article).fetchSemanticsNode().size.width
        assertTrue("the article is $wide px wide", wide >= with(compose.density) { TILE.roundToPx() })
        readable(Station.BAR, "order")

        compose.onNode(article).performClick()
        val review = hasTestTag("bar-order-review")
        wait(review and hasText(repository.money(PRICE), substring = true))
        whole(review)
        whole(hasTestTag("bar-order-send"))
        compose.onNode(review).performClick()
        wait(hasTestTag("bar-draft-line"))
        whole(hasTestTag("bar-draft-line"))
        readable(Station.BAR, "order-review")
        compose.onNode(hasTestTag("bar-order-send")).performClick()
        compose.waitForIdle()
        compose.waitUntil("ordered", 60_000) {
            Devices.waiter.station(Station.BAR).tickets.any { it.tableName == "Barra" }
        }

        // The bill of what was just ordered, and the table free again.
        wait(hasTestTag("station-screen"))
        tap(hasTestTag("pending-Barra"))
        tap(hasTestTag("pending-bill-open"))
        wait(hasTestTag("bill-screen"))
        whole(hasTestTag("bill-close"))
        readable(Station.BAR, "bill")
        compose.onNode(hasTestTag("back")).performClick()
        tap(hasTestTag("pending-Barra"))
        tap(hasTestTag("pending-close"))
        wait(hasTestTag("pending-confirm"))
        compose.onNode(hasTestTag("pending-confirm")).performClick()
        compose.waitUntil("charged", 60_000) { Devices.waiter.table(BAR_TABLE)?.sitting == null }
    }

    @Test
    fun theBarOrderButtonSaysWhereItGoes() = withBarOrder {
        val repository = DemoHouse.repository
        val review = hasTestTag("bar-order-review")
        val count = repository.text("review-count", "count" to "1") + " · " + repository.money(PRICE)
        compose.onNode(review).assertTextEquals(count)
        compose.onNode(review).performClick()
        wait(hasTestTag("bar-draft-line"))
        compose.onNode(review).assertTextEquals(repository.text("review-add"))
        whole(review)
        compose.onNode(review).performClick()
        wait(hasTestTag("bar-article-$BEER"))
        compose.onNode(review).assertTextEquals(count)
    }

    @Test
    fun backFromTheBarOrderShowsTheArticles() = withBarOrder {
        compose.onNode(hasTestTag("bar-order-review")).performClick()
        wait(hasTestTag("bar-draft-line"))
        compose.runOnUiThread { compose.activity.onBackPressedDispatcher.onBackPressed() }
        wait(hasTestTag("bar-article-$BEER"))
        compose.onNode(hasTestTag("bar-draft-line")).assertDoesNotExist()
        whole(hasTestTag("bar-order-review"))
    }

    @Test
    fun removingTheLastLineOfTheBarOrderShowsTheArticles() = withBarOrder {
        val review = hasTestTag("bar-order-review")
        compose.onNode(review).performClick()
        tap(hasTestTag("bar-draft-line"))
        wait(hasTestTag("bar-article-$BEER"))
        compose.onNode(hasTestTag("bar-draft-line")).assertDoesNotExist()
        compose.onNode(review).assertTextEquals(DemoHouse.repository.text("review")).assertIsNotEnabled()
        compose.onNode(hasTestTag("bar-order-send")).assertIsNotEnabled()
        whole(hasTestTag("bar-order-close"))
        // And the articles still take an order.
        tap(hasTestTag("bar-article-$BEER"))
        wait(review and hasText(DemoHouse.repository.money(PRICE), substring = true))
    }

    /** The bar order with one beer in it, not sent: nothing of it is left after. */
    private fun withBarOrder(test: () -> Unit) {
        Devices.barTable()
        open(Role.BAR, Station.BAR, BEER)
        val repository = DemoHouse.repository
        runBlocking { repository.act(Action.DraftClear(BAR_TABLE)) }
        try {
            tap(hasTestTag("bar-order-open"))
            tap(hasTestTag("bar-article-$BEER"))
            wait(hasTestTag("bar-order-review") and hasText(repository.money(PRICE), substring = true))
            test()
        } finally {
            runBlocking { repository.act(Action.DraftClear(BAR_TABLE)) }
        }
    }

    @Test
    fun turningThePhoneKeepsWhatIsSoldOut() {
        open(Role.KITCHEN, Station.KITCHEN, CROQUETTES)
        try {
            Devices.soldOut(CROQUETTES)
            val one = hasTestTag("sold-out-open") and hasText("1", substring = true)
            wait(one)
            turn(1) { it >= NARROW_UNDER }
            wait(hasTestTag("restock-$CROQUETTES"))
            turn(0) { it == WIDTH }
            wait(one)
        } finally {
            Devices.onSale(CROQUETTES)
        }
    }

    /** Turns the phone with the app on top, and waits for its screen. */
    private fun turn(rotation: Int, width: (Int) -> Boolean) {
        shell("wm user-rotation lock $rotation")
        compose.waitUntil("the app has turned to $rotation", 60_000) {
            width(compose.activity.resources.configuration.screenWidthDp)
        }
        wait(hasTestTag("station-screen"))
    }

    /** Waits for the node, scrolls to it and taps it. */
    private fun tap(matcher: SemanticsMatcher) {
        wait(matcher)
        compose.onNode(matcher).performScrollTo().performClick()
    }

    /** The app on the station, upright, with `article` on sale: a run before may have failed. */
    private fun open(role: Role, station: Station, article: String) {
        Devices.onSale(article)
        Devices.app(role)
        wait(hasTestTag("station-screen"))
        // The turn asked before the app was up can be undone as it comes up, and
        // the board is then the wide one: asked again with the app on top, where
        // it holds, and waited for on its own screen.
        turn(0) { it == WIDTH }
        Devices.clear(station)
    }

    private fun usable(
        station: Station,
        number: Int,
        lines: List<String>,
        tapped: UnitState,
        article: String,
        other: Role,
    ) {
        val table = id(number)
        val ticket = hasTestTag("ticket-$number")
        fun line(dish: String) = hasTestTag("line") and hasText(dish, substring = true) and hasAnyAncestor(ticket)
        fun state(dish: String): UnitState? {
            val view = Devices.waiter.table(table) ?: return null
            return (view.now + view.sections.flatMap { it.units }).firstOrNull { it.name == dish }?.state
        }
        fun availability() = Devices.waiter.soldOut().items.single { it.article == article }.availability

        lines.forEach { wait(line(it)) }
        // Without scrolling to them.
        lines.forEach { whole(line(it)) }
        readable(station, "board")
        compose.onNode(line(lines.first())).performClick()
        compose.waitForIdle()
        compose.waitUntil("tapped", 60_000) { state(lines.first()) == tapped }

        whole(hasTestTag("sold-out-open"))
        compose.onNode(hasTestTag("sold-out-open")).performClick()
        wait(hasTestTag("sold-out-screen"))
        whole(hasTestTag("sold-out-done"))
        readable(station, "sold-out")
        compose.onNode(hasTestTag("article-$article")).performScrollTo().performClick()
        wait(hasTestTag("sold-out-confirm"))
        // No picture of the question: it is a second window.
        uncut("sold-out-ask")
        compose.onNode(hasTestTag("sold-out-gone")).performClick()
        compose.waitForIdle()
        compose.waitUntil("sold out", 60_000) { availability() == Availability.SoldOut }
        compose.onNode(hasTestTag("sold-out-done")).performScrollTo().performClick()
        wait(hasTestTag("sold-out-open") and hasText("1", substring = true))
        readable(station, "board-sold-out")

        // Back on sale, for the tests that follow.
        compose.onNode(hasTestTag("sold-out-open")).performClick()
        wait(hasTestTag("sold-out-screen"))
        compose.onNode(hasTestTag("article-$article")).performScrollTo().performClick()
        compose.waitForIdle()
        compose.waitUntil("back", 60_000) { availability() == Availability.Available }
        compose.onNode(hasTestTag("sold-out-done")).performScrollTo().performClick()

        wait(hasTestTag("open-roles"))
        whole(hasTestTag("open-roles"))
        compose.onNode(hasTestTag("open-roles")).performClick()
        wait(hasTestTag("role-${other.name}"))
        compose.onNode(hasTestTag("role-${other.name}")).performScrollTo().performClick()
        compose.waitUntil("the role is $other", 60_000) { DemoHouse.repository.connection.value?.role == other }
        wait(hasTestTag("station-screen"))
    }

    private fun wait(matcher: SemanticsMatcher) = compose.waitUntilAtLeastOneExists(matcher, 60_000)

    /** On the screen from edge to edge. */
    private fun whole(matcher: SemanticsMatcher) {
        compose.onNode(matcher).assertIsDisplayed()
        val node = compose.onNode(matcher).fetchSemanticsNode()
        val shown = node.boundsInRoot
        assertTrue(
            "${node.size} shows as $shown",
            shown.width + 1 >= node.size.width && shown.height + 1 >= node.size.height,
        )
    }

    /** Takes a picture of the screen, and checks its text. */
    private fun readable(station: Station, screen: String) {
        compose.screenshot("phone-${station.name.lowercase()}-$scale-$screen")
        uncut(screen)
    }

    /** No text of the screen is cut, overlaps itself or has a word broken in the middle. */
    private fun uncut(screen: String) {
        compose.waitForIdle()
        val any = SemanticsMatcher("any") { true }
        val wrong = compose.onAllNodes(any, useUnmergedTree = true).fetchSemanticsNodes().mapNotNull { compose.cut(it) ?: compose.crowded(it) }
        assertTrue(wrong.joinToString("\n", prefix = "$screen:\n"), wrong.isEmpty())
    }

    companion object {
        @JvmStatic
        @Parameterized.Parameters(name = "text at {0}")
        fun scales() = listOf(1f, 1.5f)
    }
}
