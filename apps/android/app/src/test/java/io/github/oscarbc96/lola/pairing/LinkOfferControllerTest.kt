package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.Refused
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.Role
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The server: administration is open until its session ends. */
class LinkOfferControllerTest {
    private val asked = mutableListOf<Action>()
    private var open = true
    private val offers = LinkOfferController { action ->
        asked += action
        when {
            action is Action.ChangeRole && action.pin == "4321" -> null.also { open = true }
            action is Action.ChangeRole -> Refused("Wrong PIN.", ErrorCode.WRONG_PIN)
            open -> null
            else -> Refused("Enter the PIN again.", ErrorCode.NO_ADMIN_SESSION)
        }
    }

    @Test
    fun aCodeIsAskedForWithoutAPin() = runBlocking {
        offers.offer(Role.BAR)
        assertEquals(LinkOfferState(), offers.state.value)
        assertEquals(listOf<Action>(Action.CreatePairing(Role.BAR)), asked)
    }

    @Test
    fun anEndedSessionAsksForThePinAndThenGivesTheCode() = runBlocking {
        open = false
        offers.offer(Role.BAR)
        assertEquals(LinkOfferState("Enter the PIN again.", needsPin = true), offers.state.value)

        asked.clear()
        assertEquals("Wrong PIN.", offers.openAdministration("9999"))
        assertTrue(offers.state.value.needsPin)

        assertNull(offers.openAdministration("4321"))
        offers.offer(Role.BAR)
        assertEquals(LinkOfferState(), offers.state.value)
        assertEquals(
            listOf(
                Action.ChangeRole(Role.ADMIN, "9999"),
                Action.ChangeRole(Role.ADMIN, "4321"),
                Action.CreatePairing(Role.BAR),
            ),
            asked,
        )
    }

    @Test
    fun anotherRefusalDoesNotAskForThePin() = runBlocking {
        val refused = LinkOfferController { Refused("Too many.", ErrorCode.TOO_MANY_ATTEMPTS) }
        refused.offer(Role.BAR)
        assertEquals("Too many.", refused.state.value.problem)
        assertFalse(refused.state.value.needsPin)
    }
}
