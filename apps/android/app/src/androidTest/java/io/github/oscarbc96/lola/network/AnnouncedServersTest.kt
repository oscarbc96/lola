package io.github.oscarbc96.lola.network

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The search for the server with the mDNS of the system. The device itself
 * announces it: multicast does not reach the emulator from its host.
 */
@RunWith(AndroidJUnit4::class)
class AnnouncedServersTest {
    private val context: Context = InstrumentationRegistry.getInstrumentation().targetContext

    @Test
    fun anAnnouncedServerIsFoundWithItsAddressAndFingerprint() = runBlocking {
        val nsd = context.getSystemService(NsdManager::class.java)
        val announced = CompletableDeferred<Unit>()
        val listener = object : NsdManager.RegistrationListener {
            override fun onServiceRegistered(service: NsdServiceInfo) {
                announced.complete(Unit)
            }

            override fun onRegistrationFailed(service: NsdServiceInfo, error: Int) {
                announced.completeExceptionally(AssertionError("not announced: $error"))
            }

            override fun onServiceUnregistered(service: NsdServiceInfo) = Unit

            override fun onUnregistrationFailed(service: NsdServiceInfo, error: Int) = Unit
        }
        val service = NsdServiceInfo().apply {
            serviceName = "Lola"
            serviceType = "_lola._tcp"
            port = PORT
            setAttribute("fingerprint", FINGERPRINT)
        }
        nsd.registerService(service, NsdManager.PROTOCOL_DNS_SD, listener)
        try {
            withTimeout(30_000) {
                announced.await()
                val found = announcedServers(context).first { it.fingerprint == FINGERPRINT }
                assertTrue(found.address, found.address.endsWith(":$PORT"))
            }
        } finally {
            nsd.unregisterService(listener)
        }
    }

    private companion object {
        const val PORT = 48_443
        const val FINGERPRINT = "ab12"
    }
}
