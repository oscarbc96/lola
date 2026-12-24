package io.github.oscarbc96.lola

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.screens.PairScreen
import io.github.oscarbc96.lola.screens.TableScreen
import io.github.oscarbc96.lola.screens.TablesScreen
import io.github.oscarbc96.lola.station.StationScreen

/** Which screen is on: linking until there is a server, then tables and one table. */
@Composable
internal fun LolaNav(repository: LolaRepository, pairing: PairViewModel) {
    val connection by repository.connection.collectAsState()
    var openTable by rememberSaveable { mutableStateOf<String?>(null) }
    val current = connection ?: return
    val table = openTable
    when {
        current.link == LinkState.UNPAIRED || current.link == LinkState.UNLINKED ->
            PairScreen(repository, pairing, current.banner)

        current.role == Role.KITCHEN -> StationScreen(repository, Station.KITCHEN, current.banner)

        current.role == Role.BAR -> StationScreen(repository, Station.BAR, current.banner)

        table != null -> {
            BackHandler { openTable = null }
            TableScreen(repository, table, current.banner, onBack = { openTable = null })
        }

        else -> TablesScreen(repository, current.banner, onOpen = { openTable = it })
    }
}
