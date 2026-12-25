package io.github.oscarbc96.lola

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.test.ext.junit.runners.AndroidJUnit4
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
        compose.awaitCount(hasTestTag("unit-row"), 4)
    }

    @Test
    fun aBurgerWithoutOnionMedium() {
        compose.waitForTables()
        compose.openTable("5")
        compose.tap("tab-Carta", scroll = true)
        compose.await(article("Hamburguesa"))
        // The point is required: one tap opens the options by itself.
        compose.tap(article("Hamburguesa"))
        compose.waitForTag("options")
        compose.screenshot("Opcio1")
        compose.tap("option-Al punt", scroll = true)
        compose.tap("component-Ceba", scroll = true)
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
        compose.tap("tab-menu", scroll = true)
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
        compose.tap("menu-notes", scroll = true)
        compose.type("note-Llenties", "sense xoriço")
        compose.tap("notes-done")
        compose.tap("review")
        compose.await(hasTestTag("draft-line") and hasText("sense xoriço", substring = true))
        compose.screenshot("MenuRevisar")
        compose.tap("send")
        compose.waitForTables()
        compose.openTable("6")
        compose.awaitCount(hasTestTag("unit-row"), 5)
        compose.await(hasTestTag("unit-row") and hasText("sense xoriço", substring = true))
    }

    @Test
    fun anAllergyOfTheTableMarksWhatClashesAndWhatHasNoData() {
        compose.waitForTables()
        compose.openTable("9")
        compose.tap("allergies")
        compose.tap("allergy-GLUTEN", scroll = true)
        compose.screenshot("AlTaula")
        compose.tap("allergy-save")
        compose.waitForTag("allergy-bar")

        compose.tap("tab-Picar", scroll = true)
        compose.await(article("Pa amb tomàquet") and hasText("Conté al·lèrgia", substring = true))
        compose.screenshot("AlCarta")
        compose.tap("tab-Carta", scroll = true)
        compose.await(article("Hamburguesa") and hasText("Conté al·lèrgia", substring = true))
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

    private fun glutenAt(table: String) {
        compose.waitForTables()
        compose.openTable(table)
        compose.tap("allergies")
        compose.tap("allergy-GLUTEN", scroll = true)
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
        compose.tap("tab-menu", scroll = true)
        compose.await(hasTestTag("dish-Macarrons") and hasText("Conté al·lèrgia", substring = true))
        compose.screenshot("AlMenu")
    }

    @Test
    fun theSheetOfAnArticleListsItsAllergens() {
        compose.waitForTables()
        compose.openTable("17")
        compose.tap("tab-Carta", scroll = true)
        compose.tap(article("Hamburguesa"))
        compose.waitForTag("options")
        compose.await(hasText("Al·lèrgens: Gluten, Llet"))
    }

    @Test
    fun picarAndMenuOnOneTable() {
        compose.waitForTables()
        compose.openTable("18")
        compose.tap("tab-Picar", scroll = true)
        compose.tap(article("Croquetes"))
        compose.tap(article("Pa amb tomàquet"))
        compose.await(article("Croquetes") and hasText("1"))
        compose.screenshot("Picar")
        compose.tap("review")
        compose.waitForTag("review-screen")
        compose.screenshot("PicarRevisar")
        compose.tap("back")
        compose.screenshot("DosPicar")
        compose.tap("tab-menu", scroll = true)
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
        compose.awaitCount(hasTestTag("unit-row"), 2)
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
        compose.awaitCount(hasTestTag("unit-row"), 2)
    }

    @Test
    fun aDeviceThatTakesNoOrdersSaysSoAndKeepsTheLines() {
        compose.waitForTables()
        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("role-BAR")
        // Whatever happens, the tests after this one are a waiter's.
        try {
            compose.waitForTables()
            compose.openTable("13")
            compose.tap(article("Canya"))
            compose.tap("send")
            compose.await(hasText("no pot fer això", substring = true) and hasAnyAncestor(hasTestTag("banner")))
            compose.await(article("Canya") and hasText("1"))
            compose.screenshot("refused-order")
        } finally {
            // A failure inside the table still has to leave it to reach the roles.
            if (compose.onAllNodesWithTag("back").fetchSemanticsNodes().isNotEmpty()) compose.tap("back")
            compose.tap("who")
            compose.tap("role-WAITER")
            compose.startShift()
        }
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
