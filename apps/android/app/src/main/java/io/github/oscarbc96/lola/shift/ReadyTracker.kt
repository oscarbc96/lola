package io.github.oscarbc96.lola.shift

/** Something ready to take to a table. */
internal data class ReadyUnit(val id: String, val name: String, val table: String)

/** What to do with the notification. */
internal sealed interface ReadyNotice {
    data object Same : ReadyNotice

    data object Clear : ReadyNotice

    /** `alert` when there is something new: then it vibrates. */
    data class Show(val units: List<ReadyUnit>, val alert: Boolean) : ReadyNotice
}

/** Compares what is ready with what was, so each unit vibrates once. */
internal class ReadyTracker {
    private var last = emptyList<ReadyUnit>()

    fun update(units: List<ReadyUnit>): ReadyNotice {
        val before = last
        last = units
        val known = before.mapTo(HashSet()) { it.id }
        return when {
            units == before -> ReadyNotice.Same
            units.isEmpty() -> ReadyNotice.Clear
            else -> ReadyNotice.Show(units, alert = units.any { it.id !in known })
        }
    }
}
