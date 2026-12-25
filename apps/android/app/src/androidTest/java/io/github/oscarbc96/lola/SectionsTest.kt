package io.github.oscarbc96.lola

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.performTouchInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.station.eventually
import io.github.oscarbc96.lola.station.network
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val BEER = 1
private const val CROQUETTES = 5
private const val SALAD = 7
private const val MACARONI = 10
private const val STEW = 12
private const val HAKE = 13
private const val FLAN = 14

/**
 * Sections, marching and serving. Runs after [TakeOrderTest] against the demo
 * house; every test uses its own table. The screenshots carry the names of the
 * screens of the design.
 */
@RunWith(AndroidJUnit4::class)
class SectionsTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun act(action: Action) = runBlocking {
        val result = DemoHouse.repository.act(action)
        check(result !is ActResult.Refused) { "$action: $result" }
    }

    private fun write(table: Int, vararg articles: Int) = articles.forEach {
        act(Action.DraftAdd(DemoHouse.id(table), DemoHouse.id(it), emptyList(), emptyList(), ""))
    }

    private fun send(table: Int, vararg articles: Int, release: Release = Release.FIRST) {
        write(table, *articles)
        act(Action.SendDraft(DemoHouse.id(table), release))
    }

    /** From the tables to a table: a free one opens to order, a taken one shows it. */
    private fun open(table: Int) {
        compose.waitForTables()
        compose.openTable("$table")
    }

    private fun review(table: Int, vararg articles: Int) {
        compose.waitForTables()
        write(table, *articles)
        compose.openTable("$table")
        compose.tap("review")
        compose.waitForTag("review-screen")
    }

    private fun section(key: String, text: String) =
        hasText(text, substring = true) and hasAnyAncestor(hasTestTag("section-$key"))

    private fun grip(name: String) = hasTestTag("grip") and hasContentDescription(name, substring = true)

    /** Takes the grip of a line to the middle of what carries the tag, and holds it there. */
    private fun drag(name: String, to: String): SemanticsNodeInteraction {
        compose.await(grip(name))
        val handle = compose.onNode(grip(name))
        val from = handle.fetchSemanticsNode().boundsInRoot
        val target = compose.onNode(hasTestTag(to)).fetchSemanticsNode().boundsInRoot
        val step: Offset = (target.center - from.center) / 10f
        handle.performTouchInput {
            down(center)
            repeat(10) { moveBy(step) }
        }
        return handle
    }

    @Test
    fun aDishIsDraggedToAnotherSection() {
        review(20, SALAD, STEW)
        compose.await(section("mains", "Vedella"))
        compose.screenshot("Ordre1")
        val handle = drag("Vedella", to = "section-starters")
        compose.screenshot("Ordre2")
        handle.performTouchInput { up() }
        compose.await(section("starters", "Vedella"))
    }

    @Test
    fun theSameMoveWithoutDragging() {
        review(21, SALAD, STEW)
        compose.tap(grip("Vedella"))
        compose.waitForTag("move-sheet")
        compose.tap("move-starters")
        compose.await(section("starters", "Vedella"))
    }

    @Test
    fun aMarchCanBeUndoneForFiveSeconds() {
        compose.waitForTables()
        send(22, SALAD, STEW)
        open(22)
        compose.tap("march", scroll = false)
        compose.await(hasTestTag("undo-march") and hasText("Desfer: marxa segons"))
        compose.screenshot("Ordre4")
        compose.tap("undo-march", scroll = false)
        compose.await(hasTestTag("march"))
        compose.tap("march", scroll = false)
        compose.awaitGone(hasTestTag("undo-march"))
        compose.onAllNodes(hasTestTag("march")).assertCountEquals(0)
    }

    @Test
    fun theFirstSectionCanWait() {
        review(23, SALAD, STEW)
        compose.tap("flip-starters")
        compose.await(section("starters", "Espera"))
        compose.screenshot("Ordre7")
        compose.tap("send")
        open(23)
        compose.await(section("starters", "Següent"))
        compose.waitForTag("march")
    }

    @Test
    fun aDishGoesOutNowThoughNothingHasGone() {
        compose.waitForTables()
        send(12, SALAD, STEW, HAKE, release = Release.HOLD)
        open(12)
        compose.tap(hasTestTag("unit-row") and hasText("Lluç", substring = true), scroll = true)
        compose.waitForTag("move-sheet")
        compose.tap("send-now", scroll = true)
        // Waits on the clock of the screen: what the tap started runs on it.
        compose.waitForTag("undo-march")
        val units = DemoHouse.repository.core().table(DemoHouse.id(12))!!.sections.flatMap { it.units }
        // The rest still waits for its march.
        assertEquals(listOf("Lluç al forn"), units.filter { it.state != UnitState.WAITING }.map { it.name })
        assertEquals(3, units.size)
    }

    /** [AdminHouseTest] gave the dish its supplement. */
    @Test
    fun theSupplementOfADishFollowsItsName() {
        compose.waitForTables()
        // Taken since [PairAndSeeTablesTest].
        compose.openTable("3")
        compose.tap("table-add")
        compose.tap("tab-menu")
        compose.await(hasTestTag("dish-Hamburguesa") and hasText("Hamburguesa +3,00", substring = true))
    }

    @Test
    fun allAtOnceSendsEverySection() {
        review(24, SALAD, STEW)
        compose.tap("torns-junt")
        compose.tap("send")
        open(24)
        compose.await(section("mains", "A cuina"))
        compose.onAllNodes(hasTestTag("march")).assertCountEquals(0)
        compose.screenshot("Ordre3")
    }

    @Test
    fun cancellingWhatIsBeingMadeAsksFirst() {
        compose.waitForTables()
        send(25, BEER)
        send(25, SALAD)
        bar { bar -> tapUntil(bar, table = 25) { it != UnitState.TO_PREPARE } }
        open(25)
        compose.await(hasTestTag("unit-row") and hasText("Canya", substring = true))
        compose.screenshot("Taula")
        // Nobody has started the salad: it goes at once.
        compose.tap(hasTestTag("unit-row") and hasText("Amanida", substring = true), scroll = true)
        compose.waitForTag("move-sheet")
        compose.tap("cancel-one", scroll = true)
        compose.awaitGone(hasTestTag("unit-row") and hasText("Amanida", substring = true))

        compose.tap(hasTestTag("unit-row") and hasText("Canya", substring = true), scroll = true)
        compose.tap("cancel-one", scroll = true)
        compose.waitForTag("confirm-cancel")
        compose.tap("confirm-back")
        compose.await(hasTestTag("unit-row") and hasText("Canya", substring = true))
        compose.tap(hasTestTag("unit-row") and hasText("Canya", substring = true), scroll = true)
        compose.tap("cancel-one", scroll = true)
        compose.tap("confirm-cancel")
        compose.awaitGone(hasTestTag("unit-row") and hasText("Canya", substring = true))

        // The demo house leaves a dish on the stove at table 31.
        compose.tap("back")
        compose.waitForTables()
        open(31)
        compose.tap(hasTestTag("unit-row") and hasText("Llenties", substring = true), scroll = true)
        compose.tap("cancel-one", scroll = true)
        compose.waitForTag("confirm-cancel")
        compose.screenshot("Dialeg1")
        compose.tap("confirm-back")
        compose.await(hasTestTag("unit-row") and hasText("Llenties", substring = true))

        // A new section for it asks too, and going back leaves no section.
        compose.tap(hasTestTag("unit-row") and hasText("Llenties", substring = true), scroll = true)
        compose.tap("move-new", scroll = true)
        compose.waitForTag("confirm-cancel")
        compose.tap("confirm-back")
        compose.onAllNodes(hasTestTag("section-extra")).assertCountEquals(0)
    }

    @Test
    fun aNewSectionTakesADish() {
        compose.waitForTables()
        send(26, SALAD, STEW, HAKE)
        open(26)
        compose.tap(hasTestTag("unit-row") and hasText("Lluç", substring = true), scroll = true)
        compose.waitForTag("move-sheet")
        compose.screenshot("Ordre5")
        // Starters have gone out; desserts are there though nobody ordered any.
        compose.onAllNodes(hasTestTag("move-starters")).assertCountEquals(0)
        compose.onAllNodes(hasTestTag("move-desserts")).assertCountEquals(1)
        compose.tap("move-new", scroll = true)
        compose.await(section("extra", "Lluç"))
        compose.screenshot("Ordre6")
    }

    @Test
    fun whatIsReadyIsToServeUntilServed() {
        compose.waitForTables()
        send(27, BEER)
        send(28, BEER)
        bar { bar ->
            tapUntil(bar, table = 27) { it == UnitState.READY }
            tapUntil(bar, table = 28) { it == UnitState.READY }
        }
        compose.await(hasTestTag("per-portar") and hasText("27", substring = true))
        compose.screenshot("Portar1")
        compose.openTable("27")
        compose.await(hasTestTag("unit-row") and hasText("Preparat", substring = true))
        compose.screenshot("Portar3")
        compose.tap("back")

        compose.tap("per-portar")
        compose.waitForTag("serve-card-27")
        compose.screenshot("Portar2")
        compose.tap(served(27), scroll = true)
        compose.awaitGone(hasTestTag("serve-card-27"))
        compose.tap("undo-served")
        compose.waitForTag("serve-card-27")

        // Leaving at once still serves it, and so does pressing with no server.
        network(false)
        try {
            compose.tap(served(27), scroll = true)
            compose.awaitGone(hasTestTag("serve-card-27"))
            compose.tap("back")
            compose.waitForTables()
        } finally {
            network(true)
        }
        compose.awaitGone(hasTestTag("per-portar") and hasText("27", substring = true))
        compose.tap("per-portar")
        compose.tap(served(28), scroll = true)
        compose.awaitGone(hasTestTag("serve-card-28"))
    }

    @Test
    fun menusAndSharedDishesGoOutInOrder() {
        compose.waitForTables()
        menu(29)
        menu(29)
        act(Action.SendDraft(DemoHouse.id(29), Release.FIRST))
        open(29)
        // The two equal menus are one line each dish.
        compose.await(hasTestTag("unit-row") and hasText("Menú 1, 2", substring = true) and hasText("Vedella", substring = true))
        compose.screenshot("MenuMarxa")
        compose.tap("back")

        compose.waitForTables()
        write(30, CROQUETTES)
        menu(30)
        act(Action.SendDraft(DemoHouse.id(30), Release.FIRST))
        open(30)
        compose.await(section("first", "Croquetes"))
        compose.screenshot("DosMarxa")
    }

    @Test
    fun aMarchStaysWithoutTheNetwork() {
        compose.waitForTables()
        send(32, SALAD, STEW, HAKE)
        open(32)
        compose.waitForTag("march")
        network(false)
        try {
            compose.tap("march", scroll = false)
            compose.tap("undo-march", scroll = false)
            // The rows lose their "not sent" and move up: a tap before that lands beside the dish.
            compose.waitForTag("march")
            compose.tap(hasTestTag("unit-row") and hasText("Lluç", substring = true), scroll = true)
            compose.tap("move-new", scroll = true)
            compose.await(section("extra", "Lluç"))
            compose.tap("march", scroll = false)
            compose.waitForTag("undo-march")
        } finally {
            network(true)
        }
    }

    @Test
    fun onTheTableADishIsDraggedToANewSection() {
        compose.waitForTables()
        send(33, SALAD, STEW, HAKE)
        open(33)
        compose.await(section("mains", "Lluç"))
        drag("Vedella", to = "section-starters").performTouchInput { up() }
        compose.await(hasText("Primers: ja ha marxat"))
        compose.await(section("mains", "Vedella"))
        drag("Lluç", to = "new-section").performTouchInput { up() }
        compose.await(section("extra", "Lluç"))
        compose.onAllNodes(hasTestTag("move-sheet")).assertCountEquals(0)
    }

    @Test
    fun onTheTableADishIsDraggedToAnEmptySection() {
        compose.waitForTables()
        send(35, STEW, FLAN)
        open(35)
        compose.tap("new-section", scroll = true)
        compose.waitForTag("section-extra")
        drag("Flam", to = "section-extra").performTouchInput { up() }
        compose.await(section("extra", "Flam"))
    }

    @Test
    fun aWaitingDishGoesOutNow() {
        compose.waitForTables()
        send(2, SALAD, STEW, FLAN)
        open(2)
        compose.tap(hasTestTag("unit-row") and hasText("Vedella", substring = true), scroll = true)
        compose.waitForTag("move-sheet")
        compose.screenshot("SurtAra")
        compose.tap("send-now", scroll = true)
        compose.awaitGone(hasTestTag("section-mains"))
        compose.await(section("starters", "Vedella"))

        // Another phone marches the flam while a finger holds it: its label goes.
        drag("Flam", to = "section-starters")
        compose.waitForTag("dragged")
        val view = DemoHouse.repository.core().table(DemoHouse.id(2))!!
        act(Action.March(view.sitting!!, view.sections.single { it.canMarch }.id))
        compose.awaitGone(hasTestTag("dragged"))
    }

    @Test
    fun theTableMarksWhatClashes() {
        compose.waitForTables()
        send(34, MACARONI, STEW)
        val view = DemoHouse.repository.core().table(DemoHouse.id(34))!!
        act(Action.SetTableAllergies(view.sitting!!, listOf(Allergen.GLUTEN), "", view.shownAllergies))
        open(34)
        compose.await(hasTestTag("unit-row") and hasText("Macarrons", substring = true) and hasText("gluten", substring = true))
        compose.screenshot("TaulaAlergia")
    }

    /** A starter, a main and a dessert of the daily menu for one more person. */
    private fun menu(table: Int) {
        val id = DemoHouse.id(table)
        fun dish(article: Int, person: String?) =
            act(Action.DraftAddMenuDish(id, DemoHouse.id(1), person, DemoHouse.id(article), emptyList(), emptyList()))
        fun units() = DemoHouse.repository.core().draft(id)!!.lines.map { it.unit }
        val before = units()
        dish(MACARONI, null)
        val person = (units() - before.toSet()).single()
        dish(STEW, person)
        dish(FLAN, person)
    }

    private fun served(table: Int) =
        hasTestTag("served") and hasContentDescription("Portat a la taula $table")

    /** The bar of the house, another device in this process. */
    private fun bar(work: (LolaCore) -> Unit) = DemoHouse.bar().use { bar ->
        eventually("the bar is online") { bar.connection().link == LinkState.ONLINE }
        work(bar)
    }

    private fun tapUntil(bar: LolaCore, table: Int, done: (UnitState) -> Boolean) {
        fun mine() = bar.station(Station.BAR).queue.firstOrNull { it.table == DemoHouse.id(table) }
        eventually("the drink of table $table is at the bar") { mine() != null }
        eventually("the bar is done with table $table") {
            val item = mine() ?: return@eventually true
            if (done(item.state)) return@eventually bar.connection().sending == 0u
            bar.act(Action.Tap(item.sitting, item.unit))
            false
        }
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() {
            DemoHouse.prepare()
        }
    }
}
