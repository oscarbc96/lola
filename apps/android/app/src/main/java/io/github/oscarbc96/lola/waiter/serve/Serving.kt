package io.github.oscarbc96.lola.waiter.serve

import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ServeItem
import io.github.oscarbc96.lola.core.ServeView
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private const val UNDO_MILLIS = 5_000L

/** What was just taken to a table and can still be taken back. */
internal class Taken(val table: String, val items: List<ServeItem>)

/**
 * What the lists must not show: the dishes still to be sent, and the units sent
 * that the view still has.
 */
internal data class ServingState(val pending: List<Taken> = emptyList(), val sent: Set<String> = emptySet()) {
    /** What Undo would take back: the newest not sent yet. */
    val undo: Taken? get() = pending.lastOrNull()

    /** What is still to be taken to a table. */
    fun left(items: List<ServeItem>): List<ServeItem> {
        val gone = sent + pending.flatMap { taken -> taken.items.map { it.unit } }
        return items.filter { it.unit !in gone }
    }
}

internal open class Servings(private val scope: CoroutineScope, private val wait: suspend () -> Unit) {
    private val jobs = mutableMapOf<Taken, Job>()
    private val mutable = MutableStateFlow(ServingState())
    val state = mutable.asStateFlow()

    fun serve(repository: LolaRepository, taken: Taken) = serve(repository::act, repository.serve, taken)

    fun serve(act: suspend (Action) -> ActResult, view: Flow<ServeView?>, taken: Taken) {
        mutable.update { it.copy(pending = it.pending + taken) }
        jobs[taken] = scope.launch {
            wait()
            jobs.remove(taken)
            send(act, view, taken)
        }
    }

    private suspend fun send(act: suspend (Action) -> ActResult, view: Flow<ServeView?>, taken: Taken) {
        var hidden = taken.items.map { it.unit }.toSet()
        mutable.update { it.copy(pending = it.pending - taken, sent = it.sent + hidden) }

        fun show(units: Set<String>) {
            hidden = hidden - units
            mutable.update { it.copy(sent = it.sent - units) }
        }

        taken.items.forEach {
            if (act(Action.MarkServed(it.sitting, it.unit)) is ActResult.Refused) show(setOf(it.unit))
        }
        // The view on screen may be older than what was just done: each unit stays
        // hidden until a view no longer has it.
        if (hidden.isEmpty()) return
        view.filterNotNull().first { read ->
            show(hidden - read.items.map { it.unit }.toSet())
            hidden.isEmpty()
        }
    }

    fun undo(taken: Taken) {
        jobs.remove(taken)?.cancel() ?: return
        mutable.update { it.copy(pending = it.pending - taken) }
    }
}

/**
 * "Served" is sent after five seconds, since nothing takes it back once sent.
 * It outlives the screen: leaving it serves all the same.
 */
internal object Serving : Servings(MainScope(), { delay(UNDO_MILLIS) })
