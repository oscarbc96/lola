package io.github.oscarbc96.lola.shift

import org.junit.Assert.assertEquals
import org.junit.Test

class ReadyTrackerTest {
    private val tracker = ReadyTracker()
    private val lemonade = ReadyUnit("1", "Lemonade", "3")
    private val omelette = ReadyUnit("2", "Omelette", "5")

    @Test
    fun aNewReadyUnitVibratesOnce() {
        assertEquals(ReadyNotice.Show(listOf(lemonade), alert = true), tracker.update(listOf(lemonade)))
        assertEquals(ReadyNotice.Same, tracker.update(listOf(lemonade)))
        assertEquals(
            ReadyNotice.Show(listOf(lemonade, omelette), alert = true),
            tracker.update(listOf(lemonade, omelette)),
        )
    }

    @Test
    fun aServedUnitLeavesInSilence() {
        tracker.update(listOf(lemonade, omelette))
        assertEquals(ReadyNotice.Show(listOf(omelette), alert = false), tracker.update(listOf(omelette)))
        assertEquals(ReadyNotice.Clear, tracker.update(emptyList()))
        assertEquals(ReadyNotice.Same, tracker.update(emptyList()))
    }

    @Test
    fun aUnitThatComesBackVibratesAgain() {
        tracker.update(listOf(lemonade))
        tracker.update(emptyList())
        assertEquals(ReadyNotice.Show(listOf(lemonade), alert = true), tracker.update(listOf(lemonade)))
    }
}
