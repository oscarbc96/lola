package io.github.oscarbc96.lola.station

import android.graphics.Color
import android.media.AudioManager
import android.media.ToneGenerator
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.bill.BillClosedUndo
import io.github.oscarbc96.lola.bill.BillScreen
import io.github.oscarbc96.lola.drawToTheEdges
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.StationView
import io.github.oscarbc96.lola.theme.LolaTheme
import io.github.oscarbc96.lola.ui.ConnectionBanner
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private const val MINUTES_TICK = 30_000L
private const val CHIME_VOLUME = 100
private const val CHIME_MILLIS = 600

/** The screen of the kitchen or the bar: what to prepare, oldest first. */
@Composable
internal fun StationScreen(
    repository: LolaRepository,
    station: Station,
    banner: String?,
    barOrder: Boolean,
    onBarOrder: (Boolean) -> Unit,
    billing: String?,
    onBilling: (String?) -> Unit,
    onRoles: () -> Unit,
) {
    KeepScreenOn()
    DarkSystemBars()
    LaunchedEffect(repository) {
        while (true) {
            delay(MINUTES_TICK)
            repository.refresh()
        }
    }
    val flow = if (station == Station.KITCHEN) repository.kitchen else repository.bar
    val view by flow.collectAsState()
    Chime(view?.queue?.map { it.unit }?.toSet())
    var soldOut by rememberSaveable { mutableStateOf(false) }
    // The last sitting closed from its bill.
    var closed by rememberSaveable { mutableStateOf<String?>(null) }

    // Dark whatever the phone says: it is read from across the kitchen.
    LolaTheme(darkTheme = true) {
        Scaffold(Modifier.testTag("station-screen")) { padding ->
            val page = Modifier.fillMaxSize().padding(padding)
            when {
                soldOut -> SoldOutScreen(repository, station, page, onDone = { soldOut = false })

                billing != null -> billing?.let { sitting ->
                    // Said to be used, or the bill would leave their space again over the keyboard.
                    Box(page.consumeWindowInsets(padding)) {
                        BillScreen(repository, sitting, banner, onBack = { onBilling(null) }, onClosed = {
                            closed = sitting
                            onBilling(null)
                        })
                    }
                }

                barOrder -> BarOrder(repository, page, onDone = { onBarOrder(false) })

                else -> Row(page) {
                    Column(
                        Modifier
                            .weight(1f)
                            .verticalScroll(rememberScrollState())
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        banner?.let { ConnectionBanner(it) }
                        closed?.let { sitting ->
                            BillClosedUndo(repository, sitting) { closed = null }
                        }
                        view?.let {
                            Board(repository, station, it, onBarOrder = { onBarOrder(true) }) { sitting ->
                                onBilling(sitting)
                            }
                        }
                    }
                    Column(Modifier.width(260.dp).fillMaxHeight().padding(12.dp)) {
                        SoldOutList(
                            repository,
                            station,
                            Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()),
                            onAdd = { soldOut = true },
                        )
                        TextButton(onRoles, Modifier.fillMaxWidth().heightIn(min = 48.dp).testTag("open-roles")) {
                            Text(repository.text("who-change-role"), fontSize = 17.sp)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Board(
    repository: LolaRepository,
    station: Station,
    view: StationView,
    onBarOrder: () -> Unit,
    onBill: (String) -> Unit,
) {
    val scope = rememberCoroutineScope()
    fun tap(sitting: String, units: List<String>) {
        scope.launch { units.forEach { repository.act(Action.Tap(sitting, it)) } }
    }

    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        val name = if (station == Station.KITCHEN) "station-kitchen" else "station-bar"
        Text(repository.text(name), fontSize = 36.sp, fontWeight = FontWeight.Bold)
        if (view.tickets.isNotEmpty()) {
            Text(
                repository.text("station-summary", "count" to view.tickets.size.toString()),
                Modifier.weight(1f).padding(top = 14.dp),
                fontSize = 18.sp,
            )
        }
    }
    view.alerts.forEach { alert ->
        NoticeRow(alert.label, repository.text("station-seen")) {
            scope.launch { repository.act(Action.AcknowledgeNotice(alert.notice)) }
        }
    }
    Tickets(view.tickets) { ticket ->
        TicketCard(
            repository,
            ticket,
            onLine = { line -> tap(ticket.sitting, line.units) },
            onFinish = {
                scope.launch { repository.act(Action.Ready(ticket.sitting, ticket.finish)) }
            },
            onSeen = {
                scope.launch {
                    ticket.cancelled.forEach { repository.act(Action.AcknowledgeNotice(it)) }
                }
            },
        )
    }
    if (view.ready.isNotEmpty()) {
        Heading(repository.text("station-ready-title"))
        Tickets(view.ready) { ticket ->
            // The tap after ready starts it over.
            ReadyCard(repository, ticket) {
                ticket.lines.forEach { tap(ticket.sitting, it.units) }
            }
        }
    }
    if (view.upcoming.isNotEmpty()) {
        Heading(repository.text("station-waiting-title"))
        Tickets(view.upcoming) { UpcomingCard(it) }
    }
    if (station == Station.BAR) {
        PendingSection(repository, Modifier.fillMaxWidth().heightIn(min = 48.dp), onBarOrder, onBill)
    }
}

@Composable
private fun KeepScreenOn() {
    val view = LocalView.current
    DisposableEffect(view) {
        view.keepScreenOn = true
        onDispose { view.keepScreenOn = false }
    }
}

/** The system bars go dark with the screen, and back when it is left. */
@Composable
private fun DarkSystemBars() {
    val activity = LocalContext.current as? ComponentActivity ?: return
    DisposableEffect(activity) {
        val dark = SystemBarStyle.dark(Color.TRANSPARENT)
        activity.drawToTheEdges(dark)
        onDispose { activity.drawToTheEdges() }
    }
}

@Composable
private fun Chime(units: Set<String>?) {
    // Some devices have no tone to give.
    val tone = remember {
        runCatching { ToneGenerator(AudioManager.STREAM_NOTIFICATION, CHIME_VOLUME) }.getOrNull()
    }
    DisposableEffect(tone) { onDispose { tone?.release() } }
    Chime(units) { tone?.startTone(ToneGenerator.TONE_PROP_BEEP2, CHIME_MILLIS) }
}

/** Sounds when `units` holds one that was not there; `null` while loading. */
@Composable
internal fun Chime(units: Set<String>?, sound: () -> Unit) {
    val arrivals = remember { Arrivals() }
    LaunchedEffect(units) {
        if (units != null && arrivals.arrived(units)) sound()
    }
}
