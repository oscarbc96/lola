package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.Role
import org.junit.Assert.assertEquals
import org.junit.Test

class RoleTagsTest {
    @Test
    fun administrationSaysItAsksForThePinAlsoWhenItIsTheRoleNow() {
        assertEquals(listOf("role-now", "role-with-pin"), roleTags(Role.ADMIN, Role.ADMIN))
        assertEquals(listOf("role-with-pin"), roleTags(Role.ADMIN, Role.WAITER))
        assertEquals(listOf("role-now"), roleTags(Role.BAR, Role.BAR))
        assertEquals(emptyList<String>(), roleTags(Role.BAR, Role.WAITER))
    }
}
