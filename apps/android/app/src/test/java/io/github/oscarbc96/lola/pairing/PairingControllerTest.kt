package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.PairingException
import io.github.oscarbc96.lola.network.LocalNetworkGate
import io.github.oscarbc96.lola.network.PermissionMemory
import io.github.oscarbc96.lola.network.WifiAnswer
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

private const val QR = "a Lola code"

class PairingControllerTest {
    private class Link : PairingLink {
        val asked = mutableListOf<String>()
        var failures = ArrayDeque<PairingException>()
        var wifi = WifiOffer("Demo", "invented")

        override fun read(qr: String): WifiOffer? = wifi.takeIf { qr == QR }

        override suspend fun pair(qr: String) = answer("scanned")

        override suspend fun pairTyped(address: String, code: String) = answer("$address $code")

        private fun answer(what: String) {
            asked += what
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

    @Test
    fun nothingSecretIsEverPrinted() = runBlocking {
        pairing.scanned(QR)
        assertFalse(pairing.wifi.toString().contains("invented"))
        assertFalse(pairing.state.value.toString().contains("invented"))
    }
}
