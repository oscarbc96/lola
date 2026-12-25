package io.github.oscarbc96.lola

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs after [PairAndSeeTablesTest], in a new process and with the server gone. */
@RunWith(AndroidJUnit4::class)
class ReopenWithoutServerTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun showsTheTablesFromTheLocalCopy() {
        compose.waitForTables()
        compose.waitForTag("banner")
        DemoHouse.orderALemonade(9)
        compose.waitUntil(10_000) { DemoHouse.repository.connection.value?.unsent == 1u }
        compose.screenshot("04-tables-without-server")
    }
}
