package io.github.oscarbc96.lola.pairing

import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PinEntryTest {
    private val asked = mutableListOf<String>()
    private var answer: String? = null
    private val entry = PinEntry { pin ->
        asked += pin
        answer
    }

    private fun type(digits: String) = digits.forEach { entry.press(it) }

    @Test
    fun aPinHasFourToEightDigits() = runBlocking {
        type("123")
        assertFalse(entry.state.value.complete)
        assertFalse(entry.enter())
        assertEquals(emptyList<String>(), asked)

        type("456789")
        assertEquals("the ninth digit is not taken", 8, entry.state.value.length)
        assertTrue(entry.enter())
        assertEquals(listOf("12345678"), asked)
    }

    @Test
    fun aWrongPinIsSaidAndTheDigitsGo() = runBlocking {
        answer = "Wrong PIN."
        type("9999")
        assertFalse(entry.enter())
        assertEquals("Wrong PIN.", entry.state.value.error)
        assertEquals(0, entry.state.value.length)

        type("1")
        assertNull(entry.state.value.error)
    }

    @Test
    fun eraseTakesTheLastDigit() {
        type("12")
        entry.erase()
        entry.erase()
        entry.erase()
        assertEquals(0, entry.state.value.length)
    }

    @Test
    fun theStateNeverPrintsThePin() {
        type("4242")
        assertFalse(entry.state.value.toString().contains("4242"))
    }
}
