package io.github.oscarbc96.lola

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Runs after [PairAndSeeTablesTest], against the demo house. Every test uses its
 * own table; the screenshots carry the names of the screens of the design.
 */
@RunWith(AndroidJUnit4::class)
class TakeOrderTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private var taps = 0

    private fun counted(matcher: SemanticsMatcher, scroll: Boolean = false) {
        compose.tap(matcher, scroll)
        taps++
    }

    @Test
    fun aRoundOfFourDrinksTakesSixTaps() {
        compose.waitForTables()
        counted(tile("4"), scroll = true)
        counted(article("Canya"))
        counted(article("Canya"))
        counted(article("Cola"))
        compose.await(article("Canya") and hasText("2"))
        compose.screenshot("Begudes")
        counted(article("Aigua"))
        counted(hasTestTag("send"))
        assertTrue("$taps taps", taps <= 6)

        compose.waitForTables()
        compose.await(tile("4") and hasText("Ocupada"))
        compose.openTable("4")
        compose.awaitCount(hasTestTag("unit-row"), 3)
    }

    @Test
    fun aBurgerWithoutOnionMedium() {
        compose.waitForTables()
        compose.openTable("5")
        compose.tap("tab-Carta")
        compose.await(article("Hamburguesa"))
        // The point is required: one tap opens the options by itself.
        compose.tap(article("Hamburguesa"))
        compose.waitForTag("options")
        compose.screenshot("Opcio1")
        compose.tap("option-Al punt", scroll = true)
        compose.tap("component-Ceba", scroll = true)
        // Taking a part out says so, and does not look like adding an extra.
        compose.onNodeWithTag("component-Ceba").assert(
            SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Sense Ceba"),
        )
        compose.screenshot("Variacions")
        compose.tap("sheet-add")
        compose.tap("review")
        compose.await(hasTestTag("draft-line") and hasText("Al punt", substring = true) and hasText("Sense Ceba", substring = true))
        compose.screenshot("Revisar")
        compose.tap("send")
        compose.waitForTables()
        compose.openTable("5")
        compose.await(hasTestTag("unit-row") and hasText("Sense Ceba", substring = true))
    }

    @Test
    fun aLongPressOpensTheOptions() {
        compose.waitForTables()
        compose.openTable("7")
        compose.longPress(article("Cafè"))
        compose.waitForTag("options")
        compose.screenshot("Opcio2")
        compose.tap("option-Descafeïnat", scroll = true)
        compose.tap("sheet-add")
        compose.await(article("Cafè") and hasText("1"))
    }

    @Test
    fun aSpecialOrderNeedsNoPrice() {
        compose.waitForTables()
        compose.openTable("10")
        compose.tap("special", scroll = true)
        compose.type("special-text", "Arròs blanc per al nen")
        compose.screenshot("Especial")
        compose.tap("special-add")
        compose.tap("review")
        compose.await(hasTestTag("draft-line") and hasText("Arròs blanc per al nen", substring = true))
        compose.tap("send")
        compose.waitForTables()
        compose.openTable("10")
        compose.await(hasTestTag("unit-row") and hasText("Arròs blanc per al nen", substring = true))
    }

    @Test
    fun searchNeedsNoAccents() {
        compose.waitForTables()
        compose.openTable("12")
        compose.tap("search")
        compose.type("search-field", "tomaquet")
        compose.await(article("Pa amb tomàquet"))
        compose.awaitCount(hasTestTag("article-tile"), 1)
        compose.screenshot("Cerca")
    }

    @Test
    fun aDailyMenuForThreeWithANote() {
        compose.waitForTables()
        compose.openTable("6")
        compose.tap("tab-menu")
        compose.tap("dish-Macarrons", scroll = true)
        compose.tap("dish-Vedella guisada", scroll = true)
        compose.await(hasTestTag("menu-sum") and hasText("16,00", substring = true))
        compose.tap("diner-add")
        compose.tap("menu-same")
        compose.await(hasTestTag("menu-sum") and hasText("16,00", substring = true))
        compose.tap("diner-add")
        compose.screenshot("Menu")
        compose.tap("dish-Llenties", scroll = true)
        compose.await(hasTestTag("menu-sum") and hasText("12,00", substring = true))
        compose.screenshot("MenuTria")
        compose.tap("menu-notes")
        compose.type("note-Llenties", "sense xoriço")
        compose.tap("notes-done")
        // The dish says that it carries a note.
        compose.await(hasTestTag("dish-Llenties") and hasText("(nota)", substring = true))
        compose.screenshot("MenuNota")
        compose.tap("review")
        compose.await(hasTestTag("draft-line") and hasText("sense xoriço", substring = true))
        compose.screenshot("MenuRevisar")
        compose.tap("send")
        compose.waitForTables()
        compose.openTable("6")
        // Equal dishes of the menus share a line, with how many there are.
        compose.awaitCount(hasTestTag("unit-row"), 3)
        compose.await(hasTestTag("unit-row") and hasText("Macarrons") and hasText("2"))
        compose.await(hasTestTag("unit-row") and hasText("sense xoriço", substring = true))
    }

    @Test
    fun anAllergyOfTheTableMarksWhatClashesAndWhatHasNoData() {
        compose.waitForTables()
        compose.openTable("9")
        compose.tap("allergies")
        compose.tap("allergy-GLUTEN", scroll = true)
        // Four in a row, the fifth under the first.
        val cells = listOf("GLUTEN", "MILK", "EGGS", "NUTS", "PEANUTS").map {
            compose.onNodeWithTag("allergy-$it").fetchSemanticsNode().positionInRoot
        }
        assertEquals(1, cells.take(4).map { it.y }.distinct().size)
        assertEquals(cells[0].x, cells[4].x, 1f)
        assertTrue(cells[4].y > cells[0].y)
        compose.screenshot("AlGraella")
        compose.type("allergy-note", "menú 2, molt greu")
        compose.screenshot("AlTaula")
        compose.tap("allergy-save")
        compose.await(hasTestTag("allergy-bar") and hasText("menú 2, molt greu", substring = true))
        compose.await(hasTestTag("allergy-bar") and hasText("Gluten", substring = true))

        compose.tap("tab-Picar")
        compose.await(article("Pa amb tomàquet") and hasText("Conté gluten", substring = true))
        compose.screenshot("AlCarta")
        compose.tap("tab-Carta")
        compose.await(article("Hamburguesa") and hasText("Conté gluten", substring = true))
        compose.await(article("Amanida verda") and hasText("Falten al·lèrgens", substring = true))
        compose.tap(article("Hamburguesa"))
        compose.waitForTag("options")
        compose.screenshot("AlFitxa")
        compose.tap("sheet-close")

        compose.tap(article("Amanida verda"))
        compose.tap("review")
        compose.await(hasTestTag("draft-line") and hasText("Falten al·lèrgens", substring = true))
        compose.screenshot("AlRevisar")
    }

    @Test
    fun anOptionWarnsOnceChosen() {
        allergyAt("13", "EGGS")
        compose.tap("tab-Carta")
        compose.await(article("Hamburguesa") and hasText("Traces d'ous. Segons l'opció: ous", substring = true))
        compose.screenshot("AlCartaOpcio")
        listOf("Ou ferrat", "Bacó").forEach { extra ->
            compose.tap(article("Hamburguesa"))
            compose.waitForTag("options")
            compose.await(hasTestTag("allergens-option") and hasText("Ous"))
            compose.tap("option-Al punt", scroll = true)
            compose.tap("option-$extra", scroll = true)
            compose.screenshot("AlOpcio")
            compose.tap("sheet-add")
        }
        compose.tap("review")
        val line = hasTestTag("draft-line")
        compose.await(line and hasText("Ou ferrat", substring = true) and hasText("Conté ous"))
        compose.await(line and hasText("Bacó", substring = true) and hasText("Traces d'ous"))
        compose.screenshot("AlRevisarOpcio")
    }

    private fun glutenAt(table: String) = allergyAt(table, "GLUTEN")

    private fun allergyAt(table: String, allergy: String) {
        compose.waitForTables()
        compose.openTable(table)
        compose.tap("allergies")
        compose.tap("allergy-$allergy", scroll = true)
        compose.tap("allergy-save")
        compose.waitForTag("allergy-bar")
    }

    @Test
    fun changingTheAllergiesOpensThemFromTheReviewAndTheTable() {
        glutenAt("11")
        compose.tap(article("Canya"))
        compose.tap("review")
        compose.waitForTag("review-screen")
        compose.tap("allergy-bar")
        compose.waitForTag("allergy-sheet")
        compose.tap("allergy-save")
        compose.tap("send")
        compose.waitForTables()
        compose.openTable("11")
        compose.waitForTag("table-screen")
        compose.tap("allergy-bar")
        compose.waitForTag("allergy-sheet")
    }

    @Test
    fun theDailyMenuMarksADishThatClashes() {
        glutenAt("14")
        compose.tap("tab-menu")
        compose.await(hasTestTag("dish-Macarrons") and hasText("Conté gluten", substring = true))
        compose.screenshot("AlMenu")
    }

    @Test
    fun theSheetOfAnArticleListsItsAllergens() {
        compose.waitForTables()
        compose.openTable("17")
        compose.tap("tab-Carta")
        compose.tap(article("Hamburguesa"))
        compose.waitForTag("options")
        val has = hasTestTag("allergens-contains")
        compose.await(has and hasText("Gluten") and hasText("Llet") and !hasText("Ous"))
        val traces = hasTestTag("clash-traces")
        compose.await(traces and hasText("Traces") and hasText("Ous") and !hasText("Gluten"))
    }

    @Test
    fun picarAndMenuOnOneTable() {
        compose.waitForTables()
        compose.openTable("18")
        compose.tap("tab-Picar")
        compose.tap(article("Croquetes"))
        compose.tap(article("Pa amb tomàquet"))
        compose.await(article("Croquetes") and hasText("1"))
        compose.screenshot("Picar")
        compose.tap("review")
        compose.waitForTag("review-screen")
        compose.screenshot("PicarRevisar")
        compose.tap("back")
        compose.screenshot("DosPicar")
        compose.tap("tab-menu")
        compose.tap("dish-Macarrons", scroll = true)
        compose.screenshot("DosMenu")
        compose.tap("review")
        compose.awaitCount(hasTestTag("draft-line"), 3)
        compose.screenshot("DosRevisar")
        // What is picked at starts before the starters, named as the menu names them.
        compose.await(hasText("Primer de tot"))
        compose.await(hasText("Primers"))
    }

    @Test
    fun aRoundIsRepeatedAndEditedAndTheTableMoves() {
        compose.waitForTables()
        compose.openTable("15")
        compose.tap(article("Canya"))
        compose.tap("send")
        compose.waitForTables()

        compose.openTable("15")
        compose.tap("repeat-round")
        compose.await(hasTestTag("unit-row") and hasText("Canya") and hasText("2"))
        compose.tap("edit-round")
        compose.await(article("Canya") and hasText("1"))
        compose.tap("back")

        compose.tap("move-table", scroll = true)
        compose.tap("move-to-16", scroll = true)
        compose.waitForTables()
        // What was half written goes with the people.
        compose.await(tile("16") and hasText("A mitges"))
        compose.await(tile("15") and hasText("Lliure"))
        compose.openTable("16")
        compose.await(hasTestTag("unit-row") and hasText("Canya") and hasText("2"))
    }

    @Test
    fun everyCategoryTabIsInSightAtOnce() {
        compose.waitForTables()
        compose.openTable("19")
        compose.waitForTag("tab-menu")
        val width = compose.onRoot().fetchSemanticsNode().size.width
        listOf("Begudes", "Picar", "menu", "Carta", "Menú del dia").forEach {
            val tab = compose.onNodeWithTag("tab-$it").fetchSemanticsNode()
            val end = tab.positionInRoot.x + tab.size.width
            assertTrue("$it ends at $end of $width", tab.positionInRoot.x >= 0 && end <= width)
        }
    }

    @Test
    fun theBarOfTheDailyMenuStaysWhileTheDishesScroll() {
        compose.waitForTables()
        compose.openTable("20")
        compose.tap("tab-menu")
        compose.tap("dish-Macarrons", scroll = true)
        compose.await(hasTestTag("menu-sum") and hasText("12,00", substring = true))
        compose.onNodeWithTag("menu-sum").assertIsDisplayed()
        compose.onNodeWithTag("menu-notes").assertIsDisplayed()
        // There is nobody after the only person.
        compose.onNodeWithTag("menu-next").assertDoesNotExist()
        compose.tap("diner-add")
        // A person with no dishes has nothing to pay yet.
        compose.onNodeWithTag("menu-sum").assertTextEquals("Tria els plats")
        compose.tap("dish-Llenties", scroll = true)
        compose.await(hasTestTag("menu-sum") and hasText("12,00", substring = true))
        compose.tap("diner-1")
        compose.onNodeWithTag("menu-next").assertIsDisplayed()
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
