package io.github.oscarbc96.lola.ui

import org.junit.Assert.assertEquals
import org.junit.Test

class ColumnsTest {
    private fun at(scale: Float) = listOf(2, 4, 5).map { columnsAt(scale, it) }

    @Test
    fun normalTextKeepsEveryColumn() {
        assertEquals(listOf(2, 4, 5), at(1f))
        assertEquals("small text adds none", listOf(2, 4, 5), at(0.85f))
    }

    @Test
    fun largeTextTakesFewerColumns() {
        assertEquals(listOf(2, 3, 4), at(1.15f))
        assertEquals(listOf(1, 2, 3), at(1.5f))
        assertEquals("one is left", listOf(1, 2, 2), at(2f))
    }
}
