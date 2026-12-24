package io.github.oscarbc96.lola.network

import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ServerFinderTest {
    private class Home(var server: FoundServer?) : ServerHome {
        val tried = mutableListOf<String>()
        var liar: String? = null

        override suspend fun current(): FoundServer? = server

        override suspend fun moveTo(address: String): Boolean {
            tried += address
            return address != liar
        }
    }

    private val ours = FoundServer("192.0.2.7:7420", "aa")

    @Test
    fun aServerThatChangedAddressIsFoundByItsFingerprint() = runBlocking {
        val home = Home(ours)
        val seen = flowOf(FoundServer("192.0.2.8:7420", "bb"), FoundServer("192.0.2.9:7420", "AA"))
        assertTrue(ServerFinder(home) { seen }.find())
        assertEquals(listOf("192.0.2.9:7420"), home.tried)
    }

    @Test
    fun oneThatOnlySaysItIsOursIsNotTaken() = runBlocking {
        val home = Home(ours).apply { liar = "192.0.2.8:7420" }
        val seen = flowOf(FoundServer("192.0.2.8:7420", "aa"), FoundServer("192.0.2.9:7420", "aa"))
        assertTrue(ServerFinder(home) { seen }.find())
        assertEquals(listOf("192.0.2.8:7420", "192.0.2.9:7420"), home.tried)
    }

    @Test
    fun aPhoneThatIsNotLinkedLooksForNothing() = runBlocking {
        val home = Home(null)
        assertFalse(ServerFinder(home) { error("it searched") }.find())
    }
}
