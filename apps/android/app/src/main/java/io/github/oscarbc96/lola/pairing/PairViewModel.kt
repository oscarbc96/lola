package io.github.oscarbc96.lola.pairing

import android.os.Build
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.PairingException
import io.github.oscarbc96.lola.network.HouseNetwork
import io.github.oscarbc96.lola.network.WifiAnswer
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

private const val BETWEEN_TRIES = 3_000L

/** A pairing in progress outlives a rotation of the screen. */
internal class PairViewModel(repository: LolaRepository, network: HouseNetwork) : ViewModel() {
    private val pairing = PairingController(
        link = object : PairingLink {
            override fun read(qr: String): WifiOffer? = try {
                repository.readQr(qr).let { WifiOffer(it.wifiName, it.wifiPassword) }
            } catch (_: PairingException) {
                null
            }

            override suspend fun pair(qr: String) = repository.pair(qr, Build.MODEL)

            override suspend fun pairTyped(address: String, code: String) =
                repository.pairTyped(address, code, Build.MODEL)
        },
        gate = network.gate,
        wifiReady = network::wifiReady,
        pause = { delay(BETWEEN_TRIES) },
    )

    val state: StateFlow<PairingState> = pairing.state
    val wifi: WifiOffer? get() = pairing.wifi

    fun scanned(qr: String) = go { pairing.scanned(qr) }

    fun typed(address: String, code: String) = go { pairing.typed(address, code) }

    fun permissionAnswered() = go { pairing.permissionAnswered() }

    fun wifiAnswered(answer: WifiAnswer) = go { pairing.wifiAnswered(answer) }

    fun typeInstead() = pairing.typeInstead()

    fun scanInstead() = pairing.scanInstead()

    fun start() = pairing.start()

    private fun go(step: suspend () -> Unit) {
        viewModelScope.launch { step() }
    }
}
