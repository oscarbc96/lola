package io.github.oscarbc96.lola.network

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/** The wifis of the phone; a port so the rules run without one. */
internal interface WifiNetworks<N : Any> {
    fun watch(onAvailable: (N) -> Unit, onLost: (N) -> Unit)

    fun unwatch()

    /** Sends everything the process opens from now on through `network`. */
    fun bind(network: N?): Boolean
}

/**
 * Keeps the process on the wifi. The one of the venue has no internet, so
 * Android would send the app through mobile data, where the server is not.
 */
internal class NetworkBinder<N : Any>(
    private val networks: WifiNetworks<N>,
    private val onBound: () -> Unit,
) {
    private val isBound = MutableStateFlow(false)
    val bound: StateFlow<Boolean> = isBound
    private var current: N? = null

    fun start() = networks.watch(::available, ::lost)

    fun stop() {
        networks.unwatch()
        release()
    }

    @Synchronized
    private fun available(network: N) {
        if (!networks.bind(network)) return
        current = network
        isBound.value = true
        onBound()
    }

    @Synchronized
    private fun lost(network: N) {
        if (network == current) release()
    }

    @Synchronized
    private fun release() {
        current = null
        isBound.value = false
        networks.bind(null)
    }
}

internal class PhoneWifi(context: Context) : WifiNetworks<Network> {
    private val connectivity = context.getSystemService(ConnectivityManager::class.java)
    private var callback: ConnectivityManager.NetworkCallback? = null

    override fun watch(onAvailable: (Network) -> Unit, onLost: (Network) -> Unit) {
        val available = onAvailable
        val lost = onLost
        val request = NetworkRequest.Builder()
            .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
            .removeCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
            .build()
        val watching = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) = available(network)

            override fun onLost(network: Network) = lost(network)
        }
        callback = watching
        connectivity.requestNetwork(request, watching)
    }

    override fun unwatch() {
        callback?.let(connectivity::unregisterNetworkCallback)
        callback = null
    }

    override fun bind(network: Network?): Boolean = connectivity.bindProcessToNetwork(network)
}
