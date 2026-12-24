package io.github.oscarbc96.lola

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.screens.PairScreen
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.WaiterNav

/** Which screen is on: linking until there is a server, then the screens of the waiter. */
@Composable
internal fun LolaNav(repository: LolaRepository, pairing: PairViewModel) {
    val connection by repository.connection.collectOnMain()
    val current = connection ?: return
    if (current.link == LinkState.UNPAIRED || current.link == LinkState.UNLINKED) {
        PairScreen(repository, pairing, current.banner)
    } else {
        WaiterNav(repository, current.banner)
    }
}
