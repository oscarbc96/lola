package io.github.oscarbc96.lola

import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs after [UnsentTest], once the server is back. */
@RunWith(AndroidJUnit4::class)
class UnsentGoneTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theOrderGoesOutByItselfAndTheMarkLeaves() {
        compose.waitForTables()
        compose.await(tile("8") and hasText("Ocupada"))
        compose.openTable("8")
        compose.waitForTag("unit-row")
        compose.awaitGone(hasTestTag("unsent"))
        compose.screenshot("07-sent-after-return")
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
