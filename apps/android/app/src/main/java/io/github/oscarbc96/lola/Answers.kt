package io.github.oscarbc96.lola

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/**
 * Gives each request its own answer. The server answers in the order it was
 * asked and only says how many it has answered, so one request waits at a time.
 */
internal class Answers<S>(
    private val changes: Flow<*>,
    private val read: () -> S,
    private val count: (S) -> Long,
) {
    private val mutex = Mutex()

    /** The count that answers the last request sent, waited for or not. */
    private var last = 0L

    /** `send` says whether it asked. Gives back what was read with the answer, or `null`. */
    suspend fun ask(send: () -> Boolean): S? = mutex.withLock {
        // A caller that left before its answer is still owed one.
        val own = maxOf(count(read()), last) + 1
        if (!send()) return@withLock null
        last = own
        changes.map { read() }.first { count(it) >= own }
    }
}
