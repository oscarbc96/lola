package io.github.oscarbc96.lola.network

import org.junit.Assert.assertEquals
import org.junit.Test

class LocalNetworkGateTest {
    private class Memory(override var granted: Boolean, override var wasGranted: Boolean) : PermissionMemory

    @Test
    fun aNewPhoneHasToBeAsked() {
        val gate = LocalNetworkGate(Memory(granted = false, wasGranted = false))
        assertEquals(LocalNetwork.NEEDED, gate.state.value)
        gate.answered()
        assertEquals(LocalNetwork.DENIED, gate.state.value)
    }

    @Test
    fun aPermissionTakenAwayIsNoticedEvenInANewProcess() {
        val memory = Memory(granted = true, wasGranted = false)
        LocalNetworkGate(memory)
        memory.granted = false
        val gate = LocalNetworkGate(memory)
        assertEquals(LocalNetwork.REVOKED, gate.state.value)
        gate.answered()
        assertEquals("saying no does not hide it", LocalNetwork.REVOKED, gate.state.value)
        memory.granted = true
        gate.check()
        assertEquals(LocalNetwork.GRANTED, gate.state.value)
    }

    @Test
    fun aPermissionTakenAwayWhileRunningIsNoticed() {
        val memory = Memory(granted = true, wasGranted = false)
        val gate = LocalNetworkGate(memory)
        memory.granted = false
        gate.check()
        assertEquals(LocalNetwork.REVOKED, gate.state.value)
    }
}
