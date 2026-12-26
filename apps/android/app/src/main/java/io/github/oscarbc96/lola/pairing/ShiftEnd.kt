package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState

/** A message of the catalog, with its `count` if it has one. */
internal data class Said(val id: String, val count: UInt? = null)

/** What the dialog of the end of the shift says, and whether it ends it. */
internal data class ShiftEnd(val said: List<Said>, val ends: Boolean)

internal fun shiftEnd(connection: ConnectionView): ShiftEnd {
    val waiting = connection.unsent + connection.sending
    // A half-written order has no name yet: it would go out under the next one.
    val ends = connection.drafts == 0u
    return ShiftEnd(
        listOfNotNull(
            Said("shift-end-drafts", connection.drafts).takeUnless { ends },
            Said("shift-end-waiting", waiting).takeIf { waiting > 0u },
            // Starting a shift needs the server.
            Said("shift-end-offline").takeIf { connection.link != LinkState.ONLINE },
            Said("shift-end-text").takeIf { ends },
        ),
        ends,
    )
}
