package io.github.oscarbc96.lola.network

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import java.net.Inet4Address
import java.net.InetAddress
import kotlin.coroutines.resume
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.suspendCancellableCoroutine

/** A server somebody announces: anyone can say any fingerprint. */
internal data class FoundServer(val address: String, val fingerprint: String)

/** The server this device is linked to. */
internal interface ServerHome {
    suspend fun current(): FoundServer?

    /** Moves only if the certificate there is the linked one. */
    suspend fun moveTo(address: String): Boolean
}

/** Finds the linked server again when its address changes. */
internal class ServerFinder(
    private val home: ServerHome,
    private val search: () -> Flow<FoundServer>,
) {
    /** Looks until it is found; the caller sets the patience. */
    suspend fun find(): Boolean {
        val ours = home.current() ?: return false
        return search()
            .filter { it.fingerprint.equals(ours.fingerprint, ignoreCase = true) }
            .firstOrNull { home.moveTo(it.address) } != null
    }
}

private const val SERVICE = "_lola._tcp"

/** The servers announced in the local network, while somebody collects them. */
internal fun announcedServers(context: Context): Flow<FoundServer> {
    val nsd = context.getSystemService(NsdManager::class.java)
    return callbackFlow {
        val listener = object : NsdManager.DiscoveryListener {
            override fun onServiceFound(service: NsdServiceInfo) {
                trySend(service)
            }

            override fun onStartDiscoveryFailed(type: String, error: Int) {
                close()
            }

            override fun onServiceLost(service: NsdServiceInfo) = Unit

            override fun onDiscoveryStarted(type: String) = Unit

            override fun onDiscoveryStopped(type: String) = Unit

            override fun onStopDiscoveryFailed(type: String, error: Int) = Unit
        }
        nsd.discoverServices(SERVICE, NsdManager.PROTOCOL_DNS_SD, listener)
        // It throws if the search never started.
        awaitClose { runCatching { nsd.stopServiceDiscovery(listener) } }
    }.mapNotNull { nsd.resolve(it) }
}

/** One at a time: older systems refuse a second one while the first goes on. */
@Suppress("DEPRECATION") // The new way needs Android 14.
private suspend fun NsdManager.resolve(service: NsdServiceInfo): FoundServer? =
    suspendCancellableCoroutine { waiting ->
        resolveService(
            service,
            object : NsdManager.ResolveListener {
                override fun onResolveFailed(service: NsdServiceInfo, error: Int) {
                    if (waiting.isActive) waiting.resume(null)
                }

                override fun onServiceResolved(service: NsdServiceInfo) {
                    if (waiting.isActive) waiting.resume(service.server())
                }
            },
        )
    }

@Suppress("DEPRECATION")
private fun NsdServiceInfo.server(): FoundServer? {
    val fingerprint = attributes["fingerprint"]?.toString(Charsets.UTF_8) ?: return null
    val addresses: List<InetAddress> =
        if (Build.VERSION.SDK_INT >= 34) hostAddresses else listOfNotNull(host)
    val address = addresses.firstOrNull { it is Inet4Address } ?: return null
    return FoundServer("${address.hostAddress}:$port", fingerprint)
}
