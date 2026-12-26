package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.DailyMenu
import io.github.oscarbc96.lola.core.MenuCourse
import io.github.oscarbc96.lola.core.MenuDish
import io.github.oscarbc96.lola.core.Staff
import io.github.oscarbc96.lola.core.Table
import io.github.oscarbc96.lola.core.TableKind
import java.io.Serializable

// Tables, the daily menu and the staff as they are typed.

/** The one a zone loses with its minus button. */
internal fun lastTable(tables: List<Table>, kind: TableKind): Table? =
    tables.filter { it.kind == kind }.maxByOrNull { it.position }

internal data class DishDraft(
    val article: String,
    val course: MenuCourse,
    val supplement: String = "",
) : Serializable

internal data class MenuDraft(
    val id: String,
    val full: String = "",
    val half: String = "",
    val extra: String = "",
    val dishes: List<DishDraft> = emptyList(),
) : Serializable {
    val valid: Boolean
        get() = listOf(full, half, extra).all { parseCents(it) != null } &&
            dishes.all { (parseSupplement(it.supplement) ?: -1) >= 0 }

    /** Only of a [valid] draft. */
    fun toMenu(name: String) = DailyMenu(
        id,
        name,
        requireNotNull(parseCents(full)),
        requireNotNull(parseCents(half)),
        requireNotNull(parseCents(extra)),
        dishes.map { MenuDish(it.article, it.course, requireNotNull(parseSupplement(it.supplement))) },
    )

    companion object {
        fun from(menu: DailyMenu, separator: Char) = MenuDraft(
            menu.id,
            typed(menu.full, separator),
            typed(menu.half, separator),
            typed(menu.extraDish, separator),
            menu.dishes.map {
                DishDraft(it.article, it.course, if (it.supplement == 0L) "" else typed(it.supplement, separator))
            },
        )
    }
}

private val PIN = Regex("""[0-9]{4,8}""")

/** The new administration PIN, typed twice. Not a data class: nothing prints it. */
internal class AdminPinDraft(val pin: String = "", val again: String = "") {
    /** The id of the message that says why it cannot be saved. */
    val problem: String?
        get() = when {
            !PIN.matches(pin) -> "error-invalid-pin"
            pin != again -> "admin-pin-mismatch"
            else -> null
        }

    /** What saving it changes, or `null` when it cannot be saved. */
    fun write(): Action? = Action.SetAdminPin(pin).takeIf { problem == null }
}

/** A waiter as typed: a blank PIN keeps the one there is. */
internal data class StaffDraft(val id: String, val name: String, val pin: String = "") {
    /** What saving it changes, or `null` when it cannot be saved. A new one needs its PIN. */
    fun writes(stored: Staff?): List<Action>? {
        val named = name.trim()
        if (named.isEmpty()) return null
        if (pin.isEmpty() && stored == null) return null
        if (pin.isNotEmpty() && !PIN.matches(pin)) return null
        return listOfNotNull(
            Action.UpsertStaff(Staff(id, named)).takeIf { named != stored?.name },
            Action.SetStaffPin(id, pin).takeIf { pin.isNotEmpty() },
        )
    }
}
