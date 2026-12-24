package io.github.oscarbc96.lola.network

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class NetworkBinderTest {
    private class Phone : WifiNetworks<String> {
        val bound = mutableListOf<String?>()
        lateinit var available: (String) -> Unit
        lateinit var lost: (String) -> Unit
        var watching = false

        override fun watch(onAvailable: (String) -> Unit, onLost: (String) -> Unit) {
            available = onAvailable
            lost = onLost
            watching = true
        }

        override fun unwatch() {
            watching = false
        }

        override fun bind(network: String?): Boolean {
            bound += network
            return true
        }
    }

    private val phone = Phone()
    private var reconnects = 0
    private val binder = NetworkBinder(phone, onBound = { reconnects++ })

    @Test
    fun theProcessUsesTheWifiEvenWithoutInternet() {
        binder.start()
        assertFalse(binder.bound.value)
        phone.available("venue")
        assertEquals(listOf<String?>("venue"), phone.bound)
        assertTrue(binder.bound.value)
        assertEquals(1, reconnects)
    }

    @Test
    fun aLostWifiIsLetGoButNotTheOneThatReplacedIt() {
        binder.start()
        phone.available("venue")
        phone.available("terrace")
        phone.lost("venue")
        assertEquals(listOf<String?>("venue", "terrace"), phone.bound)
        phone.lost("terrace")
        assertEquals(null, phone.bound.last())
        assertFalse(binder.bound.value)
    }

    @Test
    fun stoppingGivesTheNetworkBack() {
        binder.start()
        phone.available("venue")
        binder.stop()
        assertEquals(null, phone.bound.last())
        assertFalse(phone.watching)
    }
}
