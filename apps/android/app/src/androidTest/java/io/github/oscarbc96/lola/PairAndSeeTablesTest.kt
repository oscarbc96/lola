package io.github.oscarbc96.lola

import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.theme.LolaLight
import org.junit.Assert.assertEquals
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Needs `lola-server` with the demo house on the host of the emulator and one
 * of its codes in the `lolaCode` argument. The device stays linked as a waiter
 * with the shift on, for the tests after it.
 */
@RunWith(AndroidJUnit4::class)
class PairAndSeeTablesTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun pairsByCodePicksARoleAndChangesIt() {
        compose.waitForTag("pair-scan")
        compose.screenshot("01-scan")
        compose.tap("pair-type")
        compose.waitForTag("pair-address")
        compose.screenshot("02-code")
        compose.tap("back")

        compose.pairByCode(DemoHouse.argument("lolaCode"))
        compose.screenshot("03-ready")
        compose.tap("pair-start")

        // The code of the demo house is one of administration.
        compose.tap("admin-nav-DEVICES")
        compose.tap("link-device")
        compose.waitForTag("link-code")
        compose.tap("link-role")
        compose.tap("link-role-BAR")
        compose.waitUntil(60_000) { offer()?.role == Role.BAR }
        compose.waitForIdle()
        compose.screenshot("04-link-a-device")
        compose.onNodeWithTag("link-warning").performScrollTo()
        compose.screenshot("04-link-without-camera")
        val code = requireNotNull(offer()).code
        DemoHouse.bar().use { it.pairTyped(DemoHouse.ADDRESS, code, "Demo bar") }

        compose.tap("back")
        compose.tap("open-roles")
        compose.waitForTag("role-WAITER")
        compose.screenshot("05-roles")
        compose.tap("role-WAITER")
        compose.waitForTag("staff-name")
        compose.screenshot("06-who")
        noStripUnderTheScreen()
        compose.startShift()
        compose.screenshot("07-tables")

        // Table 3 of the demo house has an order.
        compose.openTable("3")
        compose.waitForTag("table-screen")
        compose.waitForTag("unit-row")
        compose.screenshot("08-table")
        compose.tap("back")

        administrationAsksForItsPin()

        compose.tap("open-roles")
        compose.tap("role-WAITER")
        // A change of role ends the shift: the next waiter says who it is.
        compose.startShift()
    }

    /** The system draws nothing of its own under the app: the edge has the colour of the screen. */
    private fun noStripUnderTheScreen() {
        val picture = compose.onRoot().captureToImage().asAndroidBitmap()
        assertEquals(LolaLight.ground.toArgb(), picture.getPixel(4, picture.height - 4))
    }

    private fun administrationAsksForItsPin() {
        compose.tap("who")
        compose.tap("open-roles")
        compose.waitForTag("role-ADMIN")
        compose.screenshot("09-roles-of-a-waiter")
        compose.tap("role-ADMIN")
        compose.waitForTag("key-1")
        compose.typeKeys("9999")
        compose.tap("pin-enter")
        compose.waitForTag("pin-error")
        compose.screenshot("09-wrong-pin")
        assertEquals(Role.WAITER, DemoHouse.repository.connection.value?.role)

        compose.typeKeys(DemoHouse.ADMIN_PIN)
        compose.tap("pin-enter")
        compose.tap("admin-nav-DEVICES")
        compose.waitForTag("link-device")

        // Its session ends on its own: the PIN can be given again.
        compose.tap("open-roles")
        compose.tap("role-ADMIN")
        compose.typeKeys(DemoHouse.ADMIN_PIN)
        compose.tap("pin-enter")
        compose.tap("admin-nav-DEVICES")
        compose.waitForTag("link-device")
    }

    private fun offer() = DemoHouse.repository.session.value?.pairing

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
