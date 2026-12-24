package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.PairingException
import io.github.oscarbc96.lola.network.LocalNetwork
import io.github.oscarbc96.lola.network.LocalNetworkGate
import io.github.oscarbc96.lola.network.WifiAnswer
import kotlinx.coroutines.Job
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/** A wifi that was just saved may take this many tries to reach the server. */
private const val TRIES = 5

/** The wifi of a scanned code; not a data class, so nothing prints the password. */
internal class WifiOffer(val name: String, val password: String)

internal interface PairingLink {
    /** `null` if it is not a Lola code. */
    fun read(qr: String): WifiOffer?

    /** Throws `PairingException`. */
    suspend fun pair(qr: String)

    /** Throws `PairingException`. */
    suspend fun pairTyped(address: String, code: String)
}

internal enum class PairingStep {
    /** The camera looks for a code. */
    SCAN,

    /** The address and the code, by hand. */
    CODE,

    /** Android has to allow the local network first. */
    PERMISSION,

    /** The wifi of the code has to be joined. */
    WIFI,

    /** Talking to the server. */
    LINKING,

    /** Done; the person starts when the data is there. */
    LINKED,
}

/** `problem` is the id of a message. */
internal data class PairingState(val step: PairingStep, val problem: String? = null)

/** From a code to a linked device. Call it from one thread. */
internal class PairingController(
    private val link: PairingLink,
    private val gate: LocalNetworkGate,
    private val wifiReady: suspend () -> Unit,
    private val pause: suspend () -> Unit,
) {
    private class Plan(
        val from: PairingStep,
        var wifi: WifiOffer?,
        val tries: Int,
        val pair: suspend () -> Unit,
    )

    private val current = MutableStateFlow(PairingState(PairingStep.SCAN))
    val state: StateFlow<PairingState> = current
    private var plan: Plan? = null
    private var attempt: Job? = null

    /** A call to the server cannot be cut: the next attempt waits for the last one. */
    private val calling = Mutex()

    /** The wifi that has to be joined now. */
    val wifi: WifiOffer? get() = plan?.wifi

    suspend fun scanned(qr: String) {
        if (current.value.step != PairingStep.SCAN) return
        val offer = link.read(qr) ?: return at(PairingStep.SCAN, "pair-bad-code")
        plan = Plan(PairingStep.SCAN, offer.takeIf { it.name.isNotBlank() }, TRIES) { link.pair(qr) }
        advance()
    }

    suspend fun typed(address: String, code: String) {
        if (current.value.step != PairingStep.CODE) return
        if (address.isBlank()) return at(PairingStep.CODE, "pair-no-address")
        plan = Plan(PairingStep.CODE, wifi = null, tries = 1) { link.pairTyped(address.trim(), code) }
        advance()
    }

    fun typeInstead() = leave(PairingStep.CODE)

    fun scanInstead() = leave(PairingStep.SCAN)

    /** The system dialog closed, or the person comes back from the settings. */
    suspend fun permissionAnswered() {
        if (current.value.step != PairingStep.PERMISSION) return
        gate.answered()
        advance()
    }

    suspend fun wifiAnswered(answer: WifiAnswer) {
        if (current.value.step != PairingStep.WIFI) return
        when (answer) {
            WifiAnswer.JOINED -> {
                plan?.wifi = null
                at(PairingStep.LINKING)
                untilLeft {
                    wifiReady()
                    advance()
                }
            }

            WifiAnswer.REFUSED -> at(PairingStep.WIFI, "wifi-refused")
            WifiAnswer.FAILED -> at(PairingStep.WIFI, "wifi-failed")
        }
    }

    /** The person leaves the last screen: the device is ready to work. */
    fun start() = leave(PairingStep.SCAN)

    private fun leave(step: PairingStep) {
        plan = null
        attempt?.cancel()
        at(step)
    }

    private fun at(step: PairingStep, problem: String? = null) {
        current.value = PairingState(step, problem)
    }

    /** Goes as far as it can without the person. */
    private suspend fun advance() {
        val plan = plan ?: return
        gate.check()
        when {
            gate.state.value != LocalNetwork.GRANTED -> {
                val refused = gate.state.value == LocalNetwork.DENIED ||
                    current.value.step == PairingStep.PERMISSION
                at(PairingStep.PERMISSION, "permission-denied".takeIf { refused })
            }

            plan.wifi != null -> at(PairingStep.WIFI)
            else -> {
                at(PairingStep.LINKING)
                untilLeft { pair(plan) }
            }
        }
    }

    /** Leaving the screen stops the work, not who asked for it. */
    private suspend fun untilLeft(work: suspend () -> Unit) = coroutineScope {
        attempt = launch { work() }
    }

    private suspend fun pair(plan: Plan) {
        repeat(plan.tries) { attempt ->
            try {
                calling.withLock { plan.pair() }
                if (this.plan !== plan) return
                this.plan = null
                return at(PairingStep.LINKED)
            } catch (e: PairingException) {
                if (this.plan !== plan) return
                if (e !is PairingException.Unreachable || attempt == plan.tries - 1) {
                    this.plan = null
                    return at(plan.from, message(e))
                }
            }
            pause()
        }
    }
}

private fun message(error: PairingException): String = when (error) {
    is PairingException.BadCode -> "pair-bad-code"
    is PairingException.WrongServer -> "pair-wrong-server"
    is PairingException.Unreachable -> "pair-unreachable"
    is PairingException.Refused ->
        if (error.reason == ErrorCode.BAD_PAIRING_CODE) "pair-code-expired" else "pair-refused"

    is PairingException.Protocol, is PairingException.Storage -> "pair-failed"
}
