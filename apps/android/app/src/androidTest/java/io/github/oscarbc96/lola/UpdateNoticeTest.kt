package io.github.oscarbc96.lola

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Runs after [PairAndSeeTablesTest], with the demo server, which offers a newer
 * app. The test app may not install apps, so the tap ends at the explanation.
 */
@RunWith(AndroidJUnit4::class)
class UpdateNoticeTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun downloadsTheNewAppAndAsksToAllowIt() {
        compose.waitForTables()
        compose.waitForTag("update-notice")
        compose.screenshot("10-update-notice")

        // Taking an order is as before, with nothing over it.
        compose.onAllNodesWithTag("table-tile")[2].performScrollTo().performClick()
        compose.waitForTag("table-screen")
        compose.onAllNodesWithTag("update-notice").assertCountEquals(0)
        compose.tap("back")

        compose.tap("update-install")
        compose.waitForTag("update-permission")
        compose.screenshot("11-update-permission")
        compose.onAllNodesWithTag("update-later").onFirst().performClick()
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
