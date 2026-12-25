package io.github.oscarbc96.lola.bill

import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.DemoHouse
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.await
import io.github.oscarbc96.lola.openTable
import io.github.oscarbc96.lola.screenshot
import io.github.oscarbc96.lola.tap
import io.github.oscarbc96.lola.waitForTables
import io.github.oscarbc96.lola.waitForTag
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs after [BillTest], in a new process and with the server gone. */
@RunWith(AndroidJUnit4::class)
class BillWithoutServerTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val repository get() = DemoHouse.repository

    @Test
    fun nothingIsChargedAndTheScreenSaysWhy() {
        compose.waitForTables()
        compose.openTable("29")
        compose.tap("table-bill")
        compose.waitForTag("bill-screen")
        compose.tap("bill-mode-items")
        compose.tap(hasTestTag("bill-row") and hasText("Canya", substring = true), scroll = true)
        compose.tap("bill-pay")
        compose.await(
            hasTestTag("bill-message") and hasText(repository.text("refused-offline"), substring = true),
        )
        compose.await(hasTestTag("bill-left") and hasText(repository.money(220L), substring = true))
        compose.screenshot("bill-without-server")
        val sitting = requireNotNull(repository.core().table(DemoHouse.id(29))?.sitting)
        assertEquals(0, repository.core().bill(sitting)!!.payments.size)
    }
}
