package io.github.oscarbc96.lola.station

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.screenshot
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs before [StationTest], on the demo house as it starts: with no bar table. */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class BarWithoutTableTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theBarOrderSaysTheTableIsMissingAndCloses() {
        Devices.app(Role.BAR)
        compose.waitUntilAtLeastOneExists(hasTestTag("bar-order-open"), 60_000)
        compose.onNodeWithTag("bar-order-open").performScrollTo().performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("bar-no-table"), 60_000)
        compose.screenshot("24-bar-no-table")
        compose.onNodeWithTag("bar-close").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("bar-order-open"), 60_000)
    }
}
