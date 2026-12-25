package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.PairingException
import io.github.oscarbc96.lola.network.LocalNetworkGate
import io.github.oscarbc96.lola.network.PermissionMemory
import io.github.oscarbc96.lola.network.WifiAnswer
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.yield
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.Timeout

private const val QR = "a Lola code"

class PairingControllerTest {
    /** A failed assert before a hanging call is completed would wait for ever. */
    @get:Rule
    val timeout: Timeout = Timeout.seconds(30)

    private class Link : PairingLink {
        val asked = mutableListOf<String>()
        var failures = ArrayDeque<PairingException>()
        var wifi = WifiOffer("Demo", "invented")

        override fun read(qr: String): WifiOffer? = wifi.takeIf { qr == QR }

        override suspend fun pair(qr: String) = answer("scanned")

        override suspend fun pairTyped(address: String, code: String) = answer("$address $code")

        /** The next call hangs until this is completed; like the real one, it cannot be cancelled. */
        var hanging: CompletableDeferred<Unit>? = null

        private suspend fun answer(what: String) {
            asked += what
            hanging?.let {
                hanging = null
                withContext(NonCancellable) { it.await() }
            }
            failures.removeFirstOrNull()?.let { throw it }
        }
    }

    private class Memory(override var granted: Boolean = true) : PermissionMemory {
        override var wasGranted = false
    }

    private val link = Link()
    private val memory = Memory()
    private val pairing = PairingController(link, LocalNetworkGate(memory), wifiReady = {}, pause = {})
    private val step get() = pairing.state.value.step
    private val problem get() = pairing.state.value.problem

    @Test
    fun aScannedCodeJoinsTheWifiAndThenLinks() = runBlocking {
        pairing.scanned(QR)
        assertEquals(PairingStep.WIFI, step)
        assertEquals("Demo", pairing.wifi?.name)
        assertEquals(emptyList<String>(), link.asked)

        pairing.wifiAnswered(WifiAnswer.JOINED)
        assertEquals(PairingStep.LINKED, step)
        assertEquals(listOf("scanned"), link.asked)
        assertNull("the password is gone", pairing.wifi)

        pairing.start()
        assertEquals(PairingStep.SCAN, step)
    }

    @Test
    fun aCodeWithoutWifiLinksAtOnce() = runBlocking {
        link.wifi = WifiOffer("", "")
        pairing.scanned(QR)
        assertEquals(PairingStep.LINKED, step)
    }

    @Test
    fun anotherQrIsSaidAndTheCameraGoesOn() = runBlocking {
        pairing.scanned("https://example.org")
        assertEquals(PairingStep.SCAN, step)
        assertEquals("pair-bad-code", problem)
        pairing.scanned(QR)
        assertEquals(PairingStep.WIFI, step)
    }

    @Test
    fun withoutThePermissionItAsksBeforeTouchingTheNetwork() = runBlocking {
        memory.granted = false
        pairing.typeInstead()
        pairing.typed(" 192.0.2.7:7420 ", "12345678")
        assertEquals(PairingStep.PERMISSION, step)
        assertEquals(emptyList<String>(), link.asked)

        memory.granted = true
        pairing.permissionAnswered()
        assertEquals(PairingStep.LINKED, step)
        assertEquals(listOf("192.0.2.7:7420 12345678"), link.asked)
    }

    @Test
    fun permissionDeniedSaysWhyAndGoesOnWhenItIsGivenInTheSettings() = runBlocking {
        memory.granted = false
        pairing.scanned(QR)
        pairing.permissionAnswered()
        assertEquals(PairingStep.PERMISSION, step)
        assertEquals("permission-denied", problem)

        memory.granted = true
        pairing.permissionAnswered()
        assertEquals(PairingStep.WIFI, step)
        assertNull(problem)
    }

    @Test
    fun wifiRefusedSaysItAndCanBeTriedAgain() = runBlocking {
        pairing.scanned(QR)
        pairing.wifiAnswered(WifiAnswer.REFUSED)
        assertEquals(PairingStep.WIFI, step)
        assertEquals("wifi-refused", problem)
        assertEquals(emptyList<String>(), link.asked)

        pairing.wifiAnswered(WifiAnswer.JOINED)
        assertEquals(PairingStep.LINKED, step)
    }

    @Test
    fun aServerWithAnotherFingerprintIsRefused() = runBlocking {
        link.failures += PairingException.WrongServer()
        pairing.scanned(QR)
        pairing.wifiAnswered(WifiAnswer.JOINED)
        assertEquals(PairingStep.SCAN, step)
        assertEquals("pair-wrong-server", problem)
        assertEquals("it does not insist", 1, link.asked.size)
    }

    @Test
    fun anExpiredCodeAsksForANewOne() = runBlocking {
        link.failures += PairingException.Refused(ErrorCode.BAD_PAIRING_CODE)
        pairing.typeInstead()
        pairing.typed("192.0.2.7:7420", "12345678")
        assertEquals(PairingStep.CODE, step)
        assertEquals("pair-code-expired", problem)
    }

    @Test
    fun aWifiThatTakesAMomentIsWaitedFor() = runBlocking {
        repeat(2) { link.failures += PairingException.Unreachable() }
        pairing.scanned(QR)
        pairing.wifiAnswered(WifiAnswer.JOINED)
        assertEquals(PairingStep.LINKED, step)
        assertEquals(3, link.asked.size)
    }

    /** Scans a code without wifi and leaves while the server does not answer. */
    private suspend fun CoroutineScope.leaveWhileLinking(leave: () -> Unit): CompletableDeferred<Unit> {
        val server = CompletableDeferred<Unit>()
        link.wifi = WifiOffer("", "")
        link.hanging = server
        launch { pairing.scanned(QR) }
        repeat(5) { yield() }
        assertEquals(PairingStep.LINKING, step)
        assertEquals(listOf("scanned"), link.asked)
        leave()
        return server
    }

    @Test
    fun aFailureAfterLeavingDoesNotCloseTheCodeScreen() = runBlocking {
        repeat(5) { link.failures += PairingException.Unreachable() }
        coroutineScope {
            val server = leaveWhileLinking {
                pairing.scanInstead()
                pairing.typeInstead()
            }
            server.complete(Unit)
        }
        assertEquals(PairingState(PairingStep.CODE), pairing.state.value)
        assertEquals("it stops trying", listOf("scanned"), link.asked)
    }

    @Test
    fun aSuccessAfterLeavingDoesNotCloseTheCodeScreen() = runBlocking {
        coroutineScope { leaveWhileLinking { pairing.typeInstead() }.complete(Unit) }
        assertEquals(PairingState(PairingStep.CODE), pairing.state.value)
    }

    @Test
    fun aCodeTypedAfterLeavingIsTheOnlyAttempt() = runBlocking {
        link.failures += PairingException.Unreachable()
        coroutineScope {
            val server = leaveWhileLinking { pairing.typeInstead() }
            launch { pairing.typed("192.0.2.7:7420", "12345678") }
            repeat(5) { yield() }
            assertEquals(PairingStep.LINKING, step)
            assertEquals("not beside the first", listOf("scanned"), link.asked)
            server.complete(Unit)
        }
        assertEquals(PairingState(PairingStep.LINKED), pairing.state.value)
        assertEquals(listOf("scanned", "192.0.2.7:7420 12345678"), link.asked)
    }

    @Test
    fun leavingWhileTheWifiComesUpStopsThere() = runBlocking {
        val wifi = CompletableDeferred<Unit>()
        val slow = PairingController(link, LocalNetworkGate(memory), wifiReady = { wifi.await() }, pause = {})
        coroutineScope {
            slow.scanned(QR)
            launch { slow.wifiAnswered(WifiAnswer.JOINED) }
            repeat(5) { yield() }
            assertEquals(PairingStep.LINKING, slow.state.value.step)
            slow.typeInstead()
            wifi.complete(Unit)
        }
        assertEquals(PairingState(PairingStep.CODE), slow.state.value)
        assertEquals(emptyList<String>(), link.asked)
    }

    @Test
    fun nothingSecretIsEverPrinted() = runBlocking {
        pairing.scanned(QR)
        assertFalse(pairing.wifi.toString().contains("invented"))
        assertFalse(pairing.state.value.toString().contains("invented"))
    }
}
