package io.github.oscarbc96.lola.network

import android.content.Context
import android.net.Network
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.PairingException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

private const val WIFI_PATIENCE = 20_000L

/** A cut this short is not a change of address. */
private const val BEFORE_SEARCH = 5_000L
private const val SEARCH = 20_000L
private const val BETWEEN_SEARCHES = 30_000L

/** What the app keeps on for the network as long as its process lives. */
internal class HouseNetwork(
    context: Context,
    private val repository: LolaRepository,
    private val scope: CoroutineScope,
) {
    val gate = LocalNetworkGate(SystemPermission(context))
    private val binder = NetworkBinder<Network>(PhoneWifi(context)) {
        scope.launch { repository.reconnect() }
    }
    private val finder = ServerFinder(
        object : ServerHome {
            override suspend fun current() =
                repository.server()?.let { FoundServer(it.address, it.fingerprint) }

            override suspend fun moveTo(address: String): Boolean = try {
                repository.moveTo(address)
                true
            } catch (_: PairingException) {
                false
            }
        },
    ) { announcedServers(context) }

    fun start() {
        binder.start()
        scope.launch {
            repository.connection.map { isLost(it?.link) }.distinctUntilChanged().collectLatest { lost ->
                if (lost) delay(BEFORE_SEARCH)
                while (lost) {
                    withTimeoutOrNull(SEARCH) { finder.find() }
                    delay(BETWEEN_SEARCHES)
                }
            }
        }
    }

    /** Waits a moment for a wifi that was just saved. */
    suspend fun wifiReady() {
        withTimeoutOrNull(WIFI_PATIENCE) { binder.bound.first { it } }
    }
}

private fun isLost(link: LinkState?): Boolean = when (link) {
    LinkState.CONNECTING, LinkState.OFFLINE, LinkState.WRONG_SERVER -> true
    LinkState.ONLINE, LinkState.UNPAIRED, LinkState.UNLINKED, null -> false
}
