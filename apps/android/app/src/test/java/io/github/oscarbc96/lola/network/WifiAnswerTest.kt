package io.github.oscarbc96.lola.network

import org.junit.Assert.assertEquals
import org.junit.Test

class WifiAnswerTest {
    @Test
    fun aSavedOrKnownWifiIsJoined() {
        assertEquals(WifiAnswer.JOINED, wifiAnswer(accepted = true, results = listOf(0)))
        assertEquals(WifiAnswer.JOINED, wifiAnswer(accepted = true, results = listOf(2)))
    }

    @Test
    fun sayingNoIsARefusal() {
        assertEquals(WifiAnswer.REFUSED, wifiAnswer(accepted = false, results = null))
    }

    @Test
    fun aWifiThePhoneCouldNotSaveIsAFailure() {
        assertEquals(WifiAnswer.FAILED, wifiAnswer(accepted = true, results = listOf(1)))
        assertEquals(WifiAnswer.FAILED, wifiAnswer(accepted = true, results = null))
    }
}
