package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Role
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class RoleControllerTest {
    private val asked = mutableListOf<Action>()
    private var answer: String? = null
    private val roles = RoleController { action ->
        asked += action
        answer
    }

    @Test
    fun aRoleIsAskedForWithoutAPin() = runBlocking {
        assertEquals(RoleOutcome.CHANGED, roles.choose(Role.KITCHEN, current = Role.WAITER))
        assertEquals(listOf(Action.ChangeRole(Role.KITCHEN, null)), asked)
    }

    @Test
    fun administrationAsksForAPinFirst() = runBlocking {
        assertEquals(RoleOutcome.NEEDS_PIN, roles.choose(Role.ADMIN, current = Role.WAITER))
        assertEquals(emptyList<Action>(), asked)
        assertNull(roles.openAdministration("4321"))
        assertEquals(listOf(Action.ChangeRole(Role.ADMIN, "4321")), asked)
    }

    @Test
    fun administrationAsksForItsPinAlsoWhenItIsTheRoleNow() = runBlocking {
        assertEquals(RoleOutcome.NEEDS_PIN, roles.choose(Role.ADMIN, current = Role.ADMIN))
        assertEquals(emptyList<Action>(), asked)
        assertNull(roles.openAdministration("4321"))
        assertEquals(listOf(Action.ChangeRole(Role.ADMIN, "4321")), asked)
    }

    @Test
    fun theSameRoleIsNotAskedForAgain() = runBlocking {
        assertEquals(RoleOutcome.CHANGED, roles.choose(Role.BAR, current = Role.BAR))
        assertEquals(emptyList<Action>(), asked)
    }

    @Test
    fun aRefusalStaysOnTheScreen() = runBlocking {
        answer = "There are orders waiting."
        assertEquals(RoleOutcome.REFUSED, roles.choose(Role.BAR, current = Role.WAITER))
        assertEquals("There are orders waiting.", roles.problem.value)
    }
}
