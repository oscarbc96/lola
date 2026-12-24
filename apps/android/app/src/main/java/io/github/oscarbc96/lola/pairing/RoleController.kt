package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Role
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

internal enum class RoleOutcome { CHANGED, NEEDS_PIN, REFUSED }

/** The ids of the words on the right of the card of `role`. */
internal fun roleTags(role: Role, current: Role?): List<String> = listOfNotNull(
    when {
        role == current -> "role-now"
        role == Role.ADMIN -> "role-with-pin"
        else -> null
    },
)

/** Changes what the device is for. `ask` gives back why not, in words. */
internal class RoleController(private val ask: suspend (Action) -> String?) {
    private val current = MutableStateFlow<String?>(null)
    val problem: StateFlow<String?> = current

    suspend fun choose(role: Role, current: Role?): RoleOutcome {
        this.current.value = null
        // Also when it is the role now: its session ends on its own and the PIN opens another.
        if (role == Role.ADMIN) return RoleOutcome.NEEDS_PIN
        if (role == current) return RoleOutcome.CHANGED
        val refusal = ask(Action.ChangeRole(role, null)) ?: return RoleOutcome.CHANGED
        this.current.value = refusal
        return RoleOutcome.REFUSED
    }

    /** Why not, or `null` when it is open. */
    suspend fun openAdministration(pin: String): String? = ask(Action.ChangeRole(Role.ADMIN, pin))
}
