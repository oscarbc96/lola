package io.github.oscarbc96.lola

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import io.github.oscarbc96.lola.core.PairingException
import kotlinx.coroutines.launch

/** A pairing in progress outlives a rotation of the screen. */
class PairViewModel(private val repository: LolaRepository) : ViewModel() {
    var busy by mutableStateOf(false)
        private set

    /** Why the last try did not work, in words. */
    var error by mutableStateOf<String?>(null)
        private set

    fun pair(address: String, code: String, name: String) {
        if (busy) return
        busy = true
        error = null
        viewModelScope.launch {
            try {
                repository.pairTyped(address, code, name)
            } catch (e: PairingException) {
                error = repository.text(message(e))
            } finally {
                busy = false
            }
        }
    }
}

private fun message(error: PairingException): String = when (error) {
    is PairingException.BadCode -> "pair-bad-code"
    is PairingException.WrongServer -> "pair-wrong-server"
    is PairingException.Unreachable -> "pair-unreachable"
    is PairingException.Refused -> "pair-refused"
    is PairingException.Protocol -> "pair-failed"
    is PairingException.Storage -> "pair-failed"
}
