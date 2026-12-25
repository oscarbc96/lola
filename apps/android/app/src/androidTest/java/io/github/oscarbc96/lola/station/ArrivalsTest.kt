package io.github.oscarbc96.lola.station

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ArrivalsTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun theStationSoundsForWhatArrives() {
        var units by mutableStateOf<Set<String>?>(null)
        var sounds = 0
        compose.setContent { Chime(units) { sounds++ } }
        fun after(now: Set<String>): Int {
            units = now
            compose.waitForIdle()
            return sounds
        }
        assertEquals(0, after(setOf("a")))
        assertEquals(1, after(setOf("a", "b")))
        assertEquals(1, after(setOf("b")))
        assertEquals(2, after(setOf("b", "c")))
    }

    @Test
    fun soundsOnceForEachNewOrder() {
        val arrivals = Arrivals()
        // What is there when the screen opens is not news.
        assertFalse(arrivals.arrived(setOf("a")))
        assertFalse(arrivals.arrived(setOf("a")))
        assertTrue(arrivals.arrived(setOf("a", "b", "c")))
        assertFalse(arrivals.arrived(setOf("b", "c")))
        assertFalse(arrivals.arrived(setOf("b", "c")))
    }

    @Test
    fun soundsAgainForAnOrderThatCameBack() {
        val arrivals = Arrivals()
        arrivals.arrived(emptySet())
        assertTrue(arrivals.arrived(setOf("a")))
        // A march undone, and marched again.
        assertFalse(arrivals.arrived(emptySet()))
        assertTrue(arrivals.arrived(setOf("a")))
    }
}
