package io.github.oscarbc96.lola.e2e

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextReplacement
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.DemoHouse
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.article
import io.github.oscarbc96.lola.await
import io.github.oscarbc96.lola.awaitCount
import io.github.oscarbc96.lola.awaitGone
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.openTable
import io.github.oscarbc96.lola.screenshot
import io.github.oscarbc96.lola.station.eventually
import io.github.oscarbc96.lola.station.network
import io.github.oscarbc96.lola.station.request
import io.github.oscarbc96.lola.tap
import io.github.oscarbc96.lola.tile
import io.github.oscarbc96.lola.waitForTables
import io.github.oscarbc96.lola.waitForTag
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val TABLE = "8"
private const val TABLE_ID = 8

/** Not only the tag: without a kitchen connected there is a banner all along. */
private val offline = hasAnyAncestor(hasTestTag("banner")) and hasText("Sense wifi", substring = true)

/**
 * A whole service at one table, on the screens of the waiter, with the bar and
 * the kitchen on another device and the wifi cut in the middle. Runs after
 * [io.github.oscarbc96.lola.PairAndSeeTablesTest] and leaves the table free.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class ServiceTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun aTableFromOpeningToClosing() {
        DemoHouse.bar().use { station ->
            eventually("the bar is online") { station.connection().link == LinkState.ONLINE }
            order()
            drinksFromTheBar(station)
            marchWithTheWifiCut()
            cookAndServe(station)
            splitAndClose(station)
        }
    }

    /** Drinks, something to pick at, a starter of the card and one menu. */
    private fun order() {
        compose.waitForTables()
        compose.openTable(TABLE)
        compose.tap(article("Canya"))
        compose.tap(article("Canya"))
        compose.tap("tab-Picar")
        compose.tap(article("Croquetes"))
        compose.tap("tab-Carta")
        compose.tap(article("Amanida verda"))
        compose.tap("tab-menu")
        compose.tap("dish-Macarrons", scroll = true)
        compose.tap("dish-Vedella guisada", scroll = true)
        compose.tap("review")
        compose.waitForTag("review-screen")
        compose.screenshot("e2e-review")
        compose.tap("send")
        compose.waitForTables()
        compose.await(tile(TABLE) and hasText("Ocupada"))
    }

    private fun drinksFromTheBar(station: LolaCore) {
        prepare(station, Station.BAR)
        serve("2  Canya")
    }

    private fun marchWithTheWifiCut() {
        compose.openTable(TABLE)
        march()
        network(false)
        try {
            compose.await(offline)
            march()
            compose.screenshot("e2e-offline")
        } finally {
            network(true)
        }
        compose.awaitGone(offline)
        eventually("what was marched without the wifi is sent") {
            DemoHouse.repository.core().connection().sending == 0u
        }
        compose.tap("back")
        compose.waitForTables()
    }

    private fun march() {
        compose.tap("march", scroll = false)
        // The five seconds to undo it go by.
        compose.awaitGone(hasTestTag("undo-march"))
    }

    private fun cookAndServe(station: LolaCore) {
        // The cut was for it too, and it comes back at its own pace.
        eventually("the bar is online again") { station.connection().link == LinkState.ONLINE }
        station.request(Action.ChangeRole(Role.KITCHEN, null))
        eventually("the device is the kitchen") { station.connection().role == Role.KITCHEN }
        prepare(station, Station.KITCHEN)
        serve("1  Croquetes", "1  Amanida verda", "1  Macarrons", "1  Vedella guisada")
        // The device goes back to what the other tests expect.
        station.request(Action.ChangeRole(Role.BAR, null))
        eventually("the device is the bar again") { station.connection().role == Role.BAR }
    }

    /** Taps each dish of the table until none is left to prepare. */
    private fun prepare(station: LolaCore, at: Station) {
        // The queue keeps what is ready until it is served.
        fun mine() = station.station(at).queue
            .firstOrNull { it.table == DemoHouse.id(TABLE_ID) && it.state != UnitState.READY }
        eventually("something of the table is to prepare") { mine() != null }
        eventually("all of the table is ready") {
            val item = mine() ?: return@eventually station.connection().sending == 0u
            station.act(Action.Tap(item.sitting, item.unit))
            false
        }
    }

    /** Takes all of it at once: what is ready reaches the phone dish by dish. */
    private fun serve(vararg lines: String) {
        compose.await(hasTestTag("per-portar") and hasText(TABLE, substring = true))
        compose.tap("per-portar")
        compose.waitForTag("serve-card-$TABLE")
        lines.forEach { compose.await(hasText(it) and hasAnyAncestor(hasTestTag("serve-card-$TABLE"))) }
        compose.screenshot("e2e-serve")
        val served = hasTestTag("served") and hasContentDescription("Portat a la taula $TABLE")
        compose.tap(served, scroll = true)
        compose.awaitGone(hasTestTag("serve-card-$TABLE"))
        compose.tap("back")
        compose.waitForTables()
    }

    private fun splitAndClose(station: LolaCore) {
        // Until the seconds to undo it go by, what was taken to the table is not recorded.
        eventually("all of the table is served") {
            val view = DemoHouse.repository.core().table(DemoHouse.id(TABLE_ID))!!
            (view.now + view.sections.flatMap { it.units }).all { it.state == UnitState.SERVED }
        }
        compose.openTable(TABLE)
        compose.tap("table-bill")
        compose.waitForTag("bill-screen")
        compose.onNodeWithTag("bill-people").performTextReplacement("2")
        compose.awaitCount(hasTestTag("bill-part"), 2)
        compose.screenshot("e2e-bill")
        repeat(2) { paid ->
            // A payment locks the next tap for a moment, against double taps.
            compose.await(hasTestTag("bill-part") and isEnabled())
            compose.onAllNodesWithTag("bill-part").onFirst().performScrollTo().performClick()
            compose.awaitCount(hasTestTag("bill-part-paid"), paid + 1)
        }
        compose.await(hasTestTag("bill-close") and isEnabled())
        // All is served and paid: it closes without asking.
        compose.tap("bill-close")
        compose.waitForTables()
        compose.await(tile(TABLE) and hasText("Lliure"))
        // The phone frees it at once: the server took it if the other device sees it too.
        eventually("the payments and the closing are sent") {
            DemoHouse.repository.core().connection().sending == 0u
        }
        eventually("the table is free on the other device") {
            val table = station.table(DemoHouse.id(TABLE_ID))
            table != null && table.sitting == null
        }
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
