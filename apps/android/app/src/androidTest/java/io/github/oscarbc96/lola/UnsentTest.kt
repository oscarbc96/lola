package io.github.oscarbc96.lola

import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs with the server gone: an order taken now says it is not sent. */
@RunWith(AndroidJUnit4::class)
class UnsentTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun anOrderWithoutServerShowsOnTheTileAndTheTable() {
        compose.waitForTables()
        compose.waitForTag("banner")
        compose.openTable("8")
        compose.tap(article("Canya"))
        compose.tap("send")
        compose.waitForTables()
        compose.await(tile("8") and hasText("No enviada"))
        compose.screenshot("05-unsent-tile")
        compose.openTable("8")
        compose.await(hasTestTag("unsent"))
        compose.screenshot("06-unsent-table")
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
