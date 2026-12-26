package io.github.oscarbc96.lola

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val ROUNDS = 8

/**
 * Runs after [PairAndSeeTablesTest] and leaves the shift on, as it found it.
 * The answer to a PIN arrives from a worker thread: asked for over and over, to
 * show a composition applied off the main thread, which CI reads in logcat.
 */
@RunWith(AndroidJUnit4::class)
class AdminPinTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun entersAdministrationOverAndOver() {
        compose.waitForTables()
        compose.waitForServer()
        compose.tap("who")
        compose.tap("open-roles")
        repeat(ROUNDS) {
            compose.tap("role-ADMIN")
            compose.typeKeys(DemoHouse.ADMIN_PIN)
            compose.tap("pin-enter")
            compose.tap("admin-nav-DEVICES")
            compose.waitForTag("link-device")
            compose.tap("open-roles")
        }
        compose.tap("role-WAITER")
        compose.startShift()
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
