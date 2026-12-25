package io.github.oscarbc96.lola.bill

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ActivityScenario
import io.github.oscarbc96.lola.withKeyboard
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.await
import io.github.oscarbc96.lola.awaitCount
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.screenshot
import io.github.oscarbc96.lola.station.BEER
import io.github.oscarbc96.lola.station.Devices
import io.github.oscarbc96.lola.station.id
import io.github.oscarbc96.lola.station.order
import io.github.oscarbc96.lola.tap
import io.github.oscarbc96.lola.waitForTag
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** The bar opens the same bill, from what is left to charge. */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class BillAtBarTest {
    @get:Rule
    val compose = createEmptyComposeRule()

    @Test
    fun theBarChargesInPartsAndCanReopen() {
        Devices.app(Role.BAR)
        Devices.waiter.order(id(20), BEER, BEER)
        ActivityScenario.launch(MainActivity::class.java).use {
            lateinit var activity: MainActivity
            it.onActivity { shown -> activity = shown }
            compose.tap("pending-20")
            compose.tap("pending-bill-open")
            compose.waitForTag("bill-screen")
            compose.screenshot("bill-bar")
            // A tablet in landscape: the bottom bar stays over the keyboard, just over it.
            compose.withKeyboard(activity, "bill-people", "bill-no-receipt", snug = 20.dp)
            repeat(2) { paid ->
                // A payment locks the next tap for a moment, against double taps.
                compose.await(hasTestTag("bill-part") and isEnabled())
                compose.onAllNodesWithTag("bill-part").onFirst().performClick()
                compose.awaitCount(hasTestTag("bill-part-paid"), paid + 1)
            }
            compose.await(hasTestTag("bill-close") and isEnabled())
            compose.tap("bill-close")
            compose.tap("bill-confirm")
            compose.waitForTag("bill-closed-undo")
            compose.tap("bill-closed-undo")
            compose.waitForTag("pending-20")
        }
    }
}
