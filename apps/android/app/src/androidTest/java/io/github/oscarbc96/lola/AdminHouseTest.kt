package io.github.oscarbc96.lola

import android.os.ParcelFileDescriptor
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.Presence
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.TableKind
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val ARTICLE = "Demo croquettes"
private const val MAIN_DISH = "Hamburguesa"
private const val BREAD = "Pa amb tomàquet"
private const val WAITER = "Zeta demo"

/**
 * Runs after [AdminCartaTest], which leaves its article; leaves the house with
 * its 35 tables, one waiter and the shift on, as the tests after it expect.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class AdminHouseTest {
    // The v2 rule queues effects on the test dispatcher: with the old one a view
    // that arrives on a worker thread recomposes there, and Android refuses.
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun administersTheHouse() {
        compose.waitForTables()
        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("role-ADMIN")
        compose.typeKeys(DemoHouse.ADMIN_PIN)
        compose.tap("pin-enter")
        compose.waitForTag("article-row")

        DemoHouse.bar().use { bar ->
            editAndDeleteAnArticle(bar)
            dailyMenu(bar)
            tables(bar)
            waiters(bar)
        }
        devicesAndWifi()

        compose.tap("open-roles")
        compose.tap("role-WAITER")
        compose.startShift()
    }

    private fun editAndDeleteAnArticle(bar: LolaCore) {
        compose.waitForTag("article-row")
        openTheArticle()
        // Nothing typed: the notice of a new app may stay.
        compose.waitForTag("variation-add")
        compose.tap("variation-add")
        compose.type("variation-name", "Salsa")
        compose.type("option-name-1", "A part")
        compose.tap("option-allergens-1", scroll = true)
        compose.tap("allergen-MUSTARD")
        compose.tap("allergen-EGGS")
        compose.tap("allergen-EGGS")
        compose.screenshot("16-option-allergens")
        compose.tap("allergen-done")
        compose.await(hasTestTag("option-allergens-1") and hasText("Ous (Traces), Mostassa", substring = true))
        // Installing now would lose what is typed.
        compose.onAllNodesWithTag("update-notice").assertCountEquals(0)
        compose.screenshot("16-article-variations")
        staysAboveTheKeyboard("variation-name", "article-save")
        compose.tap("article-save")
        compose.waitUntil(60_000) { bar.adminArticles().any { it.variations.firstOrNull()?.name == "Salsa" } }
        val option = bar.adminArticles().first { it.name == ARTICLE }.variations.first().options.single()
        val held = option.allergens.associate { it.allergen to it.presence }
        assertEquals(mapOf(Allergen.EGGS to Presence.TRACES, Allergen.MUSTARD to Presence.CONTAINS), held)

        openTheArticle()
        compose.waitForTag("article-delete")
        compose.onNodeWithTag("article-delete").performScrollTo()
        compose.screenshot("16-article-variations-end")
        compose.tap("article-delete")
        compose.screenshot("17-delete-article")
        compose.tap("dialog-confirm")
        compose.waitUntil(60_000) { bar.adminArticles().none { it.name == ARTICLE } }
    }

    /** The list is longer than the screen: searched for first. */
    private fun openTheArticle() {
        compose.type("article-search", "croquettes")
        compose.waitUntilAtLeastOneExists(hasText(ARTICLE), 30_000)
        compose.onAllNodes(hasText(ARTICLE))[0].performSemanticsAction(SemanticsActions.OnClick)
    }

    private fun dailyMenu(bar: LolaCore) {
        compose.tap("admin-nav-MENU")
        activateStaysAboveTheKeyboard()
        compose.type("menu-full", "15,50")
        compose.type("menu-half", "10,50")
        compose.type("menu-extra", "5")
        compose.tap("menu-add-MAIN")
        compose.tap("menu-pick-$MAIN_DISH")
        compose.type("menu-supplement-$MAIN_DISH", "3")
        compose.screenshot("18-menu")
        dishAllergens(bar)
        compose.tap("admin-nav-TABLES")
        compose.waitForTag("dialog-confirm")
        compose.tap("dialog-cancel")
        compose.tap("menu-activate")
        compose.screenshot("19-menu-activate")
        compose.tap("dialog-confirm")
        compose.waitUntil(60_000) { bar.adminMenus().singleOrNull()?.full == 1550L }
        // The dishes of the house carry none.
        assertEquals(listOf(300L), bar.adminMenus().single().dishes.map { it.supplement }.filter { it > 0 })
        compose.screenshot("20-menu-active")
    }

    /** The row of a dish says what its components hold and what was added by hand. */
    private fun dishAllergens(bar: LolaCore) {
        fun row(dish: String) = "menu-allergens-$dish"
        fun added() = bar.adminArticles().first { it.name == BREAD }.addedAllergens.map { it.allergen }
        fun says(words: String) = compose.waitUntil(60_000) {
            val button = hasTestTag(row(BREAD)) and isEnabled() and hasText("Al·lèrgens: $words")
            compose.onAllNodes(button).fetchSemanticsNodes().isNotEmpty()
        }
        compose.onNodeWithTag(row(MAIN_DISH)).performScrollTo()
        compose.screenshot("18-menu-dish")
        // Eggs from an option, gluten and milk from what it is made of.
        compose.onNodeWithTag(row(MAIN_DISH)).assertTextEquals("Al·lèrgens: Gluten, Llet, Ous")
        compose.onNodeWithTag(row("Llenties")).assertTextEquals("Al·lèrgens: No en té cap")

        // Only from what it is made of.
        compose.tap("menu-add-STARTER", scroll = true)
        compose.tap("menu-pick-$BREAD", scroll = true)
        compose.waitForTag(row(BREAD))
        compose.onNodeWithTag(row(BREAD)).assertTextEquals("Al·lèrgens: Gluten")
        // Closing the picker scrolls back to the focused surcharge; scroll once that is over.
        compose.waitForIdle()
        compose.onNodeWithTag(row(BREAD)).performScrollTo().assertIsDisplayed()
        compose.screenshot("18-menu-dish-components")
        // Nothing added by hand, and still the grid does not offer "none".
        compose.tap(row(BREAD))
        compose.onNodeWithTag("allergen-done").assertTextEquals("Fet")
        compose.tap("allergen-EGGS")
        compose.tap("allergen-done")
        compose.waitUntil(60_000) { added() == listOf(Allergen.EGGS) }
        says("Gluten, Ous")
        // Back as it was, for the tests that follow.
        compose.tap(row(BREAD))
        compose.tap("allergen-EGGS")
        compose.tap("allergen-EGGS")
        compose.tap("allergen-done")
        compose.waitUntil(60_000) { added().isEmpty() }
        says("Gluten")
        compose.onNode(hasContentDescription("Treure $BREAD dels components")).performScrollTo().performClick()
    }

    private fun tables(bar: LolaCore) {
        fun count(kind: TableKind) = bar.adminTables().count { it.kind == kind }
        compose.tap("admin-nav-TABLES")
        compose.tap("table-add-TERRACE")
        compose.waitUntil(60_000) { count(TableKind.TERRACE) == 21 }
        compose.tap("table-remove-TERRACE")
        compose.screenshot("21-remove-table")
        compose.tap("dialog-confirm")
        compose.waitUntil(60_000) { count(TableKind.TERRACE) == 20 }
        // The house has its bar table already.
        compose.tap("bar-remove")
        compose.tap("dialog-confirm")
        compose.waitUntil(60_000) { count(TableKind.BAR) == 0 }
        compose.tap("bar-add")
        compose.waitUntil(60_000) { count(TableKind.BAR) == 1 }
        compose.screenshot("22-tables")
    }

    private fun waiters(bar: LolaCore) {
        compose.tap("admin-nav-STAFF")
        compose.tap("staff-add")
        compose.type("staff-new-name", WAITER)
        compose.type("staff-new-pin", "2468")
        compose.screenshot("23-staff")
        compose.tap("staff-new-save")
        compose.waitUntil(60_000) { bar.adminStaff().any { it.name == WAITER } }
        startsAShiftWith(bar, bar.adminStaff().first { it.name == WAITER }.id, "2468")
        compose.waitForTag("staff-delete-$WAITER")
        compose.tap("staff-delete-$WAITER")
        compose.screenshot("24-dialog")
        compose.tap("dialog-confirm")
        compose.waitUntil(60_000) { bar.adminStaff().none { it.name == WAITER } }
    }

    private fun devicesAndWifi() {
        compose.tap("admin-nav-DEVICES")
        // Saved first: the QR carries it.
        compose.tap("admin-wifi")
        compose.type("wifi-name", "Demo")
        compose.type("wifi-password", "invented")
        compose.onAllNodes(hasText("Es detecta sol. No cal internet.")).assertCountEquals(1)
        compose.screenshot("28-wifi")
        compose.tap("back")
        compose.waitForTag("dialog-confirm")
        compose.tap("dialog-cancel")
        compose.tap("wifi-save")
        compose.waitForTag("admin-wifi")

        compose.tap("link-device")
        compose.waitForTag("link-code")
        // The arrow of the header, and what to type without a camera.
        compose.onAllNodes(hasText("Enrere")).assertCountEquals(0)
        compose.onAllNodes(hasText("Demo")).assertCountEquals(1)
        compose.onAllNodes(hasText("Adreça")).assertCountEquals(1)
        compose.screenshot("25-qr")
        compose.waitUntil(60_000) { DemoHouse.repository.session.value?.pairing != null }
        val code = requireNotNull(DemoHouse.repository.session.value?.pairing).code
        val files = InstrumentationRegistry.getInstrumentation().targetContext.filesDir
        LolaCore(File(files, "demo-extra").absolutePath).use { it.pairTyped(DemoHouse.ADDRESS, code, "Demo extra") }
        compose.tap("back")

        compose.waitForTag("unlink-Demo extra")
        compose.screenshot("26-devices")
        compose.tap("unlink-Demo extra")
        compose.screenshot("27-unlink")
        compose.tap("dialog-confirm")
        compose.waitUntil(60_000) {
            compose.onAllNodes(hasTestTag("unlink-Demo extra")).fetchSemanticsNodes().isEmpty()
        }
    }

    /** The PIN that was typed here opens a shift on another device. */
    private fun startsAShiftWith(other: LolaCore, staff: String, pin: String) {
        fun becomes(role: Role) {
            compose.waitUntil(60_000) { other.act(Action.ChangeRole(role, null)) is ActResult.Requested }
            compose.waitUntil(60_000) { other.connection().role == role }
        }
        // Only a waiter device opens shifts, and this one is the bar for the tests that follow.
        becomes(Role.WAITER)
        // The PIN goes to the server after the name: it may not have it yet.
        compose.waitUntil(60_000) {
            val before = other.session().answers
            if (other.act(Action.StartShift(staff, pin)) !is ActResult.Requested) return@waitUntil false
            compose.waitUntil(30_000) { other.session().answers > before }
            other.session().error == null
        }
        becomes(Role.BAR)
    }

    /**
     * With the keyboard out, the button of the menu is still over it. The only
     * test that needs the keyboard: the run has it off, and it is on for this.
     */
    private fun activateStaysAboveTheKeyboard() {
        softKeyboard(true)
        try {
            staysAboveTheKeyboard("menu-full", "menu-activate")
        } finally {
            softKeyboard(false)
        }
    }

    private fun softKeyboard(on: Boolean) {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        val command = "settings put secure show_ime_with_hard_keyboard ${if (on) 1 else 0}"
        // Read to its end: the setting is written by then.
        ParcelFileDescriptor.AutoCloseInputStream(automation.executeShellCommand(command)).use { it.readBytes() }
    }

    private fun staysAboveTheKeyboard(field: String, button: String) {
        fun keyboard() = compose.runOnUiThread {
            ViewCompat.getRootWindowInsets(compose.activity.window.decorView)
                ?.getInsets(WindowInsetsCompat.Type.ime())
                ?.bottom ?: 0
        }
        fun leave() = compose.runOnUiThread {
            val window = compose.activity.window
            compose.activity.currentFocus?.clearFocus()
            WindowCompat.getInsetsController(window, window.decorView).hide(WindowInsetsCompat.Type.ime())
        }
        compose.waitForTag(field)
        // The emulator can drop the first request for its keyboard: asked again.
        var asked = 0
        do {
            if (asked > 0) leave()
            compose.onNodeWithTag(field).performClick()
            val out = runCatching { compose.waitUntil(10_000) { keyboard() > 0 } }.isSuccess
        } while (!out && ++asked < 3)
        assertTrue("no keyboard for $field", keyboard() > 0)
        compose.waitUntil("$button over the keyboard", 10_000) {
            // The handle of the cursor is a second root.
            val window = compose.onAllNodes(isRoot()).onFirst().fetchSemanticsNode().size.height
            compose.onNodeWithTag(button).fetchSemanticsNode().boundsInRoot.bottom <= window - keyboard()
        }
        leave()
        compose.waitUntil(30_000) { keyboard() == 0 }
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
