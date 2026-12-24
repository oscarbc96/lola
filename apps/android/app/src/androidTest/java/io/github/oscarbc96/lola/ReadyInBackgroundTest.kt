package io.github.oscarbc96.lola

import android.accessibilityservice.AccessibilityService
import android.app.Notification
import android.app.NotificationManager
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.lifecycle.Lifecycle
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.shift.READY_CHANNEL
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs after [PairAndSeeTablesTest]: a waiter with the shift on, and a bar in another folder. */
@RunWith(AndroidJUnit4::class)
class ReadyInBackgroundTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val notifications =
        instrumentation.targetContext.getSystemService(NotificationManager::class.java)

    @Test
    fun aReadyUnitIsNotifiedWithTheAppInTheBackground() {
        compose.waitForTables()
        eventually("the shift is on") { notifications.activeNotifications.isNotEmpty() }
        eventually("online") { DemoHouse.repository.connection.value?.link == LinkState.ONLINE }
        instrumentation.uiAutomation.performGlobalAction(AccessibilityService.GLOBAL_ACTION_HOME)
        eventually("in the background") {
            !compose.activityRule.scenario.state.isAtLeast(Lifecycle.State.STARTED)
        }

        DemoHouse.orderALemonade(5)
        DemoHouse.bar().use { bar ->
            eventually("the bar is online") { bar.connection().link == LinkState.ONLINE }
            finishTheLemonade(bar)
        }

        eventually("the notification") { ready() != null }
        val shown = ready()!!.notification
        val text = shown.extras.getCharSequence(Notification.EXTRA_TEXT).toString()
        assertTrue(text, text.contains("Demo lemonade") && text.contains("5"))
        val channel = notifications.getNotificationChannel(READY_CHANNEL)
        assertNotNull(channel)
        assertTrue("it vibrates", channel.shouldVibrate())
    }

    private fun ready() =
        notifications.activeNotifications.firstOrNull { it.notification.channelId == READY_CHANNEL }

    /** Taps what is on table 5 until the bar has nothing left to do with it. */
    private fun finishTheLemonade(bar: LolaCore) {
        // A tap on what is ready takes it back, so it is not one more to do.
        fun mine() = bar.station(Station.BAR).queue
            .firstOrNull { it.table == DemoHouse.id(5) && it.state != UnitState.READY }
        eventually("the order at the bar") { mine() != null }
        eventually("ready") {
            mine()?.let { bar.act(Action.Tap(it.sitting, it.unit)) }
            mine() == null && bar.connection().unsent == 0u && bar.connection().sending == 0u
        }
    }

    private fun eventually(what: String, check: () -> Boolean) {
        val end = System.currentTimeMillis() + 60_000
        while (!check()) {
            assertTrue("never: $what", System.currentTimeMillis() < end)
            Thread.sleep(100)
        }
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
