package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.Refused
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Refusal

internal sealed interface Written {
    data object Done : Written

    /** The session of administration ended: its PIN opens another. */
    data object NeedsPin : Written

    data class No(val message: String) : Written
}

/**
 * Changes made from administration. The server keeps the session in memory, so
 * it is asked first; `say` puts a refusal of the core in words.
 */
internal class AdminWrites(
    private val ask: suspend (Action) -> Refused?,
    private val act: suspend (Action) -> ActResult,
    private val say: (Refusal) -> String,
) {
    /** With no actions, only asks whether administration is open. */
    suspend fun write(vararg actions: Action): Written = TODO()
}
