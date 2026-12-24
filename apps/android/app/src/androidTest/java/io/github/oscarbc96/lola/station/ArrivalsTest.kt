package io.github.oscarbc96.lola.station

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ArrivalsTest {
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
