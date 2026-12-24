package io.github.oscarbc96.lola

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map

/** Waits for the answer of the server to what is asked. */
internal class Answers<S>(
    private val changes: Flow<*>,
    private val read: () -> S,
    private val count: (S) -> Long,
) {
    /** `send` says whether it asked. Gives back what was read with the answer, or `null`. */
    suspend fun ask(send: () -> Boolean): S? {
        val before = count(read())
        if (!send()) return null
        return changes.map { read() }.first { count(it) > before }
    }
}
