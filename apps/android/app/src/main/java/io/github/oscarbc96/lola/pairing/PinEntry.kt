package io.github.oscarbc96.lola.pairing

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

internal const val SHORTEST_PIN = 4
internal const val LONGEST_PIN = 8

/** What a PIN screen shows: how many digits, never which ones. */
internal data class PinState(val length: Int = 0, val busy: Boolean = false, val error: String? = null) {
    val complete: Boolean get() = length >= SHORTEST_PIN
}

/** The digits of a PIN until they are asked about. `ask` gives back why not, in words. */
internal class PinEntry(private val ask: suspend (String) -> String?) {
    private var digits = ""
    private val current = MutableStateFlow(PinState())
    val state: StateFlow<PinState> = current

    fun press(digit: Char) {
        if (current.value.busy || digits.length == LONGEST_PIN) return
        change(digits + digit)
    }

    fun erase() {
        if (!current.value.busy) change(digits.dropLast(1))
    }

    /** Whether it was the right one. */
    suspend fun enter(): Boolean {
        val pin = digits
        if (current.value.busy || !current.value.complete) return false
        current.value = current.value.copy(busy = true)
        var error: String? = null
        try {
            error = ask(pin)
        } finally {
            digits = ""
            current.value = PinState(error = error)
        }
        return error == null
    }

    private fun change(to: String) {
        digits = to
        current.value = PinState(to.length)
    }
}
