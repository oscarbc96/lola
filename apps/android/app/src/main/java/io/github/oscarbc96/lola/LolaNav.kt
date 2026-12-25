package io.github.oscarbc96.lola

import android.Manifest
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import io.github.oscarbc96.lola.admin.AdminScreen
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.network.LocalNetwork
import io.github.oscarbc96.lola.network.LocalNetworkGate
import io.github.oscarbc96.lola.pairing.PairViewModel
import io.github.oscarbc96.lola.pairing.PairingScreen
import io.github.oscarbc96.lola.pairing.PairingStep
import io.github.oscarbc96.lola.pairing.PermissionScreen
import io.github.oscarbc96.lola.pairing.RoleScreen
import io.github.oscarbc96.lola.pairing.WaiterPinScreen
import io.github.oscarbc96.lola.pairing.WhoButton
import io.github.oscarbc96.lola.pairing.has
import io.github.oscarbc96.lola.screens.TableScreen
import io.github.oscarbc96.lola.screens.TablesScreen
import io.github.oscarbc96.lola.shift.ShiftService
import io.github.oscarbc96.lola.shift.shiftOn
import io.github.oscarbc96.lola.station.StationScreen
import io.github.oscarbc96.lola.theme.LolaTheme
import io.github.oscarbc96.lola.update.WithUpdate

/** What is open over the start screen of the role. */
private enum class Over { NOTHING, ROLES, WAITER }

/** Which screen is on: linking, the role, who the waiter is, then the start screen of the role. */
@Composable
internal fun LolaNav(repository: LolaRepository, gate: LocalNetworkGate, pairing: PairViewModel) {
    val connection by repository.connection.collectAsState()
    val linking by pairing.state.collectAsState()
    val permission by gate.state.collectAsState()
    var over by rememberSaveable { mutableStateOf(Over.NOTHING) }
    var withoutPermission by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(permission) {
        // Taken away again, it is asked for again.
        if (permission == LocalNetwork.GRANTED) withoutPermission = false
    }
    val current = connection ?: return
    val unlinked = current.link == LinkState.UNPAIRED || current.link == LinkState.UNLINKED
    val close = { over = Over.NOTHING }
    if (current.shiftOn) KeepShift()
    when {
        unlinked || linking.step == PairingStep.LINKING || linking.step == PairingStep.LINKED ->
            PairingScreen(repository, pairing, current)

        permission != LocalNetwork.GRANTED && !withoutPermission ->
            PermissionScreen(repository, gate, onGoOn = { withoutPermission = true })

        over == Over.ROLES -> RoleScreen(repository, current, onDone = close)

        over == Over.WAITER || (current.role == Role.WAITER && !current.shiftOn) ->
            WaiterPinScreen(repository, current, onRoles = { over = Over.ROLES }, onDone = close)

        else -> StartScreen(
            repository,
            current,
            onRoles = { over = Over.ROLES },
            onWaiter = { over = Over.WAITER },
        )
    }
}

/** The first screen of each role: the one place to plug them in. */
@Composable
private fun StartScreen(
    repository: LolaRepository,
    connection: ConnectionView,
    onRoles: () -> Unit,
    onWaiter: () -> Unit,
) {
    when (connection.role) {
        Role.ADMIN -> {
            // Installing a new app closes this one: not while something is not saved.
            var unsaved by remember { mutableStateOf(false) }
            WithUpdate(repository, connection, shown = !unsaved) {
                AdminScreen(repository, connection, onRoles) { unsaved = it }
            }
        }
        Role.WAITER -> Tables(repository, connection, onWaiter)
        Role.KITCHEN -> StationWithUpdate(repository, connection, Station.KITCHEN, onRoles)
        Role.BAR -> StationWithUpdate(repository, connection, Station.BAR, onRoles)
        // No role yet.
        null -> Tables(repository, connection, onRoles)
    }
}

@Composable
private fun StationWithUpdate(
    repository: LolaRepository,
    connection: ConnectionView,
    station: Station,
    onRoles: () -> Unit,
) {
    var ordering by rememberSaveable { mutableStateOf(false) }
    // The notice and the edge of the system are as dark as the station.
    LolaTheme(darkTheme = true) {
        WithUpdate(repository, connection, shown = !ordering) {
            StationScreen(repository, station, connection.banner, ordering, { ordering = it }, onRoles)
        }
    }
}

@Composable
private fun Tables(repository: LolaRepository, connection: ConnectionView, onWho: () -> Unit) {
    var openTable by rememberSaveable { mutableStateOf<String?>(null) }
    val table = openTable
    WithUpdate(repository, connection, shown = table == null) {
        TablesOrTable(repository, connection, table, onWho) { openTable = it }
    }
}

@Composable
private fun TablesOrTable(
    repository: LolaRepository,
    connection: ConnectionView,
    table: String?,
    onWho: () -> Unit,
    open: (String?) -> Unit,
) {
    if (table != null) {
        BackHandler { open(null) }
        TableScreen(repository, table, connection.banner, onBack = { open(null) })
    } else {
        val name = connection.staffName ?: repository.text("role-title")
        TablesScreen(
            repository,
            connection.banner,
            onOpen = open,
            who = { WhoButton(repository, name, onWho) },
        )
    }
}

/** The service of the shift starts while the app is in front; it ends on its own. */
@Composable
private fun KeepShift() {
    val context = LocalContext.current
    val ask = rememberLauncherForActivityResult(RequestPermission()) {}
    var asked by rememberSaveable { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        ShiftService.start(context)
        if (Build.VERSION.SDK_INT >= 33 && !asked && !context.has(Manifest.permission.POST_NOTIFICATIONS)) {
            asked = true
            ask.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
}
