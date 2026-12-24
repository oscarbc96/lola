package io.github.oscarbc96.lola

import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertNotNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Needs `lola-server` with the demo house on the host of the emulator and one
 * of its codes in the `lolaCode` argument.
 */
@RunWith(AndroidJUnit4::class)
class PairAndSeeTablesTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun pairsByTypedAddressAndCodeAndSeesTheTables() {
        val code = InstrumentationRegistry.getArguments().getString("lolaCode")
        assertNotNull("pass -e lolaCode", code)
        compose.waitForTag("pair-address")
        compose.screenshot("01-pairing")
        compose.onNodeWithTag("pair-address").performTextInput("10.0.2.2:7420")
        compose.onNodeWithTag("pair-code").performTextInput(code!!)
        compose.onNodeWithTag("pair-button").performScrollTo().performClick()

        compose.waitForTables()
        compose.screenshot("02-tables")

        // Table 3 of the demo house has an order.
        compose.onAllNodesWithTag("table-tile")[2].performScrollTo().performClick()
        compose.waitForTag("table-screen")
        compose.waitForTag("unit-row")
        compose.screenshot("03-table")
    }
}
