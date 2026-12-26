package io.github.oscarbc96.lola

import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.station.eventually
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val FIRST_PIN = "313233"
private const val NEW_PIN = "414243"
private const val SECOND = "Demo 2"
private const val SECOND_PIN = "212223"

/**
 * Needs a house with no administration PIN (`demo_house ... no-pin`) and one of
 * its codes in the `lolaCode` argument, on an app with nothing saved.
 */
@RunWith(AndroidJUnit4::class)
class FirstAdminPinTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun setsThePinEntersWithItAndEndsAShift() {
        compose.pairByCode(DemoHouse.argument("lolaCode"))
        compose.tap("pair-start")

        setThePin()
        addAWaiter()
        compose.tap("open-roles")
        compose.tap("role-WAITER")
        compose.startShift()
        enterAdministration(FIRST_PIN)

        compose.tap("admin-pin")
        save(NEW_PIN, NEW_PIN)
        compose.awaitGone(hasTestTag("admin-pin-save"))
        compose.tap("open-roles")
        compose.tap("role-WAITER")
        compose.startShift()
        enterAdministration(NEW_PIN)

        twoWaitersOneAfterTheOther()
    }

    private fun setThePin() {
        compose.waitForTag("admin-pin-notice")
        compose.screenshot("pin-notice")
        compose.tap("admin-pin-notice")
        save("3132", "3133")
        compose.await(problem("admin-pin-mismatch"))
        compose.screenshot("pin-mismatch")
        save("31", "31")
        compose.await(problem("error-invalid-pin"))
        save(FIRST_PIN, FIRST_PIN)
        compose.awaitGone(hasTestTag("admin-pin-save"))
        compose.awaitGone(hasTestTag("admin-pin-notice"))
    }

    /** The words are a node of their own, inside the box that has the tag. */
    private fun problem(id: String) =
        hasAnyAncestor(hasTestTag("admin-pin-problem")) and hasText(DemoHouse.repository.text(id))

    private fun save(pin: String, again: String) {
        compose.type("admin-pin-new", pin)
        compose.type("admin-pin-again", again)
        compose.tap("admin-pin-save")
    }

    private fun addAWaiter() {
        compose.tap("admin-nav-STAFF")
        compose.tap("staff-add")
        compose.type("staff-new-name", SECOND)
        compose.type("staff-new-pin", SECOND_PIN)
        compose.tap("staff-new-save")
        compose.waitForTag("staff-$SECOND-name")
        // The name is listed before the PIN is answered: leaving then would ask first.
        compose.awaitGone(hasTestTag("staff-$SECOND-save"))
    }

    /** From the tables: the PIN opens administration. */
    private fun enterAdministration(pin: String) {
        compose.waitForServer()
        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("role-ADMIN")
        compose.typeKeys(pin)
        compose.tap("pin-enter")
        compose.tap("admin-nav-DEVICES")
        compose.waitForTag("link-device")
    }

    private fun twoWaitersOneAfterTheOther() {
        compose.tap("open-roles")
        compose.tap("role-WAITER")
        compose.startShift()
        DemoHouse.orderALemonade(11)
        eventually("the first order is sent") { sent() }

        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("shift-end")
        compose.screenshot("shift-end")
        compose.tap("dialog-confirm")
        // The app asks who is working.
        compose.tap(hasTestTag("staff-name") and hasText(SECOND), scroll = true)
        compose.typeKeys(SECOND_PIN)
        compose.tap("pin-enter")
        compose.waitForTables()
        DemoHouse.orderALemonade(12)
        eventually("the second order is sent") { sent() }

        eventually("each order has the name of its waiter") {
            val bar = DemoHouse.repository.core().station(Station.BAR)
            val who = (bar.tickets + bar.upcoming).associate { it.tableName to it.who }
            who["11"] == "Demo" && who["12"] == SECOND
        }
    }

    private fun sent() = DemoHouse.repository.core().connection().let { it.sending == 0u && it.unsent == 0u }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
