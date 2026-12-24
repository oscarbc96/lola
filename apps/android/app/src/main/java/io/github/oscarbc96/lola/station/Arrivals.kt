package io.github.oscarbc96.lola.station

/** Tells a new order from one already on screen, so the station sounds once for it. */
internal class Arrivals {
    private var seen: Set<String>? = null

    fun arrived(units: Set<String>): Boolean {
        val before = seen
        seen = before.orEmpty() + units
        return before != null && !before.containsAll(units)
    }
}
