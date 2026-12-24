package io.github.oscarbc96.lola

import androidx.compose.ui.test.junit4.createAndroidComposeRule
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
        compose.screenshot("04-tables-without-server")
    }
}
