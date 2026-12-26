package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.Refused
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.Refusal
import io.github.oscarbc96.lola.core.Role

internal sealed interface Written {
    data object Done : Written

    /** The session of administration ended: its PIN opens another. */
    data object NeedsPin : Written

    data class No(val message: String) : Written
}

/** What only the server answers. */
private fun Action.answered(): Boolean = when (this) {
    is Action.SetStaffPin, is Action.SetAdminPin, is Action.SetWifi, is Action.UnlinkDevice -> true
    Action.ListDevices, Action.BackupStatus -> true
    else -> false
}

/**
 * Changes made from administration. The server keeps the session in memory, so
 * it is asked first; `say` puts a refusal of the core in words.
 */
internal class AdminWrites(
    private val ask: suspend (Action) -> Refused?,
    private val act: suspend (Action) -> ActResult,
    private val say: (Refusal) -> String,
    /** What to say when the connection ended while the administration PIN was saved. */
    private val pinUnsure: () -> String,
) {
    /** Whether the house has no administration PIN yet, or `null` when the server did not say. */
    suspend fun lacksPin(): Boolean? =
        // Asked with no PIN, the server only says which it is: it never counts as a wrong try.
        when (ask(Action.ChangeRole(Role.ADMIN, null))?.reason) {
            ErrorCode.NO_PIN -> true
            ErrorCode.WRONG_PIN -> false
            else -> null
        }

    /** With no actions, only asks whether administration is open. */
    suspend fun write(vararg actions: Action): Written {
        ask(Action.ListDevices)?.let { return it.written() }
        for (action in actions) {
            if (action.answered()) {
                // Waited for: an answer nobody waits for would be taken by the next request.
                ask(action)?.let {
                    // The server may have saved the PIN before the answer was lost.
                    return if (it.dropped && action is Action.SetAdminPin) Written.No(pinUnsure()) else it.written()
                }
            } else {
                val result = act(action)
                if (result is ActResult.Refused) return Written.No(say(result.refusal))
            }
        }
        return Written.Done
    }

    private fun Refused.written(): Written =
        if (reason == ErrorCode.NO_ADMIN_SESSION) Written.NeedsPin else Written.No(message)
}
