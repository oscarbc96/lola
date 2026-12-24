package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.Refused
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.Role
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/** `needsPin`: the session of administration ended and its PIN opens another. */
internal data class LinkOfferState(val problem: String? = null, val needsPin: Boolean = false)

/** Asks for the code that links another device. */
internal class LinkOfferController(private val ask: suspend (Action) -> Refused?) {
    private val current = MutableStateFlow(LinkOfferState())
    val state: StateFlow<LinkOfferState> = current

    suspend fun offer(role: Role) {
        val refused = ask(Action.CreatePairing(role))
        current.value = LinkOfferState(refused?.message, refused?.reason == ErrorCode.NO_ADMIN_SESSION)
    }

    /** Why not, or `null` when it is open. */
    suspend fun openAdministration(pin: String): String? = ask(Action.ChangeRole(Role.ADMIN, pin))?.message
}
