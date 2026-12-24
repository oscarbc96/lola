package io.github.oscarbc96.lola.pairing

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.network.LocalNetwork
import io.github.oscarbc96.lola.network.LocalNetworkGate

/** A linked device that may not reach the local network any more. */
@Composable
internal fun PermissionScreen(repository: LolaRepository, gate: LocalNetworkGate, onGoOn: () -> Unit) {
    val state by gate.state.collectAsState()
    val problem = when (state) {
        LocalNetwork.REVOKED -> repository.text("permission-revoked")
        LocalNetwork.DENIED -> repository.text("permission-denied")
        LocalNetwork.NEEDED, LocalNetwork.GRANTED -> null
    }
    LinkPage(repository.text("permission-title"), help = null, Modifier.testTag("permission")) {
        AskPermission(repository, problem, gate::answered)
        BigButton(repository.text("permission-later"), onGoOn, quiet = true)
    }
}
