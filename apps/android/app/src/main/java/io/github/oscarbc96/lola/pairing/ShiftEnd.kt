package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.ConnectionView

/** A message of the catalog, with its `count` if it has one. */
internal data class Said(val id: String, val count: UInt? = null)

/** What the dialog of the end of the shift says, and whether it ends it. */
internal data class ShiftEnd(val said: List<Said>, val ends: Boolean)

internal fun shiftEnd(connection: ConnectionView): ShiftEnd {
    val waiting = connection.unsent + connection.sending
    return ShiftEnd(
        listOfNotNull(Said("shift-end-waiting", waiting).takeIf { waiting > 0u }, Said("shift-end-text")),
        ends = true,
    )
}
