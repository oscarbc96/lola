package io.github.oscarbc96.lola

import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs after [UnsentTest], with the server still gone: ending the shift says what waits. */
@RunWith(AndroidJUnit4::class)
class EndShiftUnsentTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theDialogSaysHowManyWaitAndCancellingKeepsTheShift() {
        compose.waitForTables()
        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("shift-end")
        val waiting = requireNotNull(DemoHouse.repository.connection.value).unsent
        assertTrue("nothing waits", waiting > 0u)
        val said = DemoHouse.repository.text("shift-end-waiting", "count" to waiting.toString())
        compose.await(hasText(said, substring = true))
        compose.screenshot("shift-end-unsent")
        compose.tap("dialog-cancel")
        assertNotNull(DemoHouse.repository.connection.value?.staff)
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
