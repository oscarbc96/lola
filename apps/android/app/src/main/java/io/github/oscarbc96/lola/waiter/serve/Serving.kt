package io.github.oscarbc96.lola.waiter.serve

import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ServeItem
import kotlinx.coroutines.Job
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private const val UNDO_MILLIS = 5_000L

/** What was just taken to a table and can still be taken back. */
internal class Taken(val table: String, val items: List<ServeItem>)

/**
 * "Served" is sent after five seconds, since nothing takes it back once sent.
 * It outlives the screen: leaving it serves all the same.
 */
internal object Serving {
    private val scope = MainScope()
    private val jobs = mutableMapOf<Taken, Job>()
    private val state = MutableStateFlow<List<Taken>>(emptyList())

    /** Oldest first. */
    val pending = state.asStateFlow()

    fun serve(repository: LolaRepository, taken: Taken) {
        state.update { it + taken }
        jobs[taken] = scope.launch {
            delay(UNDO_MILLIS)
            jobs.remove(taken)
            taken.items.forEach { repository.act(Action.MarkServed(it.sitting, it.unit)) }
            state.update { it - taken }
        }
    }

    fun undo(taken: Taken) {
        jobs.remove(taken)?.cancel() ?: return
        state.update { it - taken }
    }

    /** What is still to be taken to a table. */
    fun left(items: List<ServeItem>, pending: List<Taken>): List<ServeItem> {
        val gone = pending.flatMap { taken -> taken.items.map { it.unit } }.toSet()
        return items.filter { it.unit !in gone }
    }
}
