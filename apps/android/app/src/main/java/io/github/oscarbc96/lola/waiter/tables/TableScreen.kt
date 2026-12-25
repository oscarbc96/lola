package io.github.oscarbc96.lola.waiter.tables

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.SendState
import io.github.oscarbc96.lola.core.TileStatus
import io.github.oscarbc96.lola.core.UnitView
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.AllergyBar
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.courseName
import io.github.oscarbc96.lola.waiter.order.AllergySheet
import io.github.oscarbc96.lola.waiter.detail

/** What a table has ordered, what is not sent yet, another round and moving it. */
@Composable
internal fun TableScreen(
    repository: LolaRepository,
    table: String,
    banner: String?,
    onBack: () -> Unit,
    onOrder: () -> Unit,
    onMove: (Action) -> Unit,
    onRepeat: () -> Unit,
) {
    val flow = remember(table) { repository.table(table) }
    val view by flow.collectOnMain()
    var moving by remember { mutableStateOf(false) }
    var changing by remember { mutableStateOf(false) }
    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.testTag("table-screen"),
            bottomBar = {
                Choice(
                    repository.text("add"),
                    onOrder,
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(12.dp).testTag("table-add"),
                    primary = true,
                    height = 60,
                )
            },
        ) { padding ->
            Column(
                Modifier
                    .fillMaxSize()
                    .padding(padding)
                    .verticalScroll(rememberScrollState())
                    .padding(12.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                val shown = view
                Header(repository, shown?.let { repository.text("table-title", "name" to it.name) }.orEmpty(), onBack)
                banner?.let { ConnectionBanner(it) }
                if (shown == null) return@Column
                AllergyBar(repository, shown.allergies) { changing = true }
                if (shown.send == SendState.UNSENT) {
                    Box(Modifier.testTag("unsent")) { ConnectionBanner(repository.text("order-unsent")) }
                }
                if (shown.now.isEmpty() && shown.sections.isEmpty()) {
                    Text(repository.text("table-empty"))
                }
                if (shown.now.isNotEmpty()) {
                    Section(repository, repository.courseName(null), shown.now)
                }
                shown.sections.filter { it.units.isNotEmpty() }.forEach { section ->
                    Section(repository, repository.courseName(section.course), section.units)
                }
                if (shown.lastRound.isNotEmpty()) {
                    val round = shown.lastRound.joinToString { "${it.count} × ${it.name}" }
                    Text(round, fontSize = 15.sp)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Choice(
                            repository.text("repeat-round"),
                            onRepeat,
                            Modifier.weight(1f).testTag("repeat-round"),
                        )
                        Choice(
                            repository.text("edit-round"),
                            {
                                repository.tap(Action.DraftRepeat(table))
                                onOrder()
                            },
                            Modifier.testTag("edit-round"),
                        )
                    }
                }
                val sitting = shown.sitting ?: return@Column
                Choice(
                    repository.text("move-table"),
                    { moving = !moving },
                    Modifier.fillMaxWidth().testTag("move-table"),
                )
                if (moving) {
                    FreeTables(repository) { onMove(Action.MoveSitting(sitting, it)) }
                }
            }
        }
        if (changing) {
            AllergySheet(
                repository,
                table,
                view?.name.orEmpty(),
                view?.sitting,
                view?.allergies.orEmpty(),
            ) { changing = false }
        }
    }
}

@Composable
private fun FreeTables(repository: LolaRepository, onPick: (String) -> Unit) {
    val view by repository.tables.collectOnMain()
    val free = view?.tables.orEmpty().filter { it.status == TileStatus.FREE }
    if (view != null && free.isEmpty()) Text(repository.text("move-none"))
    free.chunked(3).forEach { row ->
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            row.forEach { tile ->
                Choice(
                    repository.text("move-to", "name" to tile.name),
                    { onPick(tile.id) },
                    Modifier.weight(1f).testTag("move-to-${tile.name}"),
                )
            }
            repeat(3 - row.size) { Box(Modifier.weight(1f)) }
        }
    }
}

@Composable
private fun Section(repository: LolaRepository, title: String, units: List<UnitView>) {
    Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold)
    Surface(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.surface,
    ) {
        Column { units.forEach { UnitRow(repository, it) } }
    }
}

@Composable
private fun UnitRow(repository: LolaRepository, unit: UnitView) {
    Column(
        Modifier
            .fillMaxWidth()
            .testTag("unit-row")
            .semantics(mergeDescendants = true) {}
            .padding(12.dp),
    ) {
        Text(unit.name, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
        val detail = repository.detail(unit.choices, unit.removed, unit.note)
        if (detail.isNotEmpty()) Text(detail)
        unit.sendLabel?.let { label ->
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (unit.send == SendState.UNSENT) {
                    Icon(Icons.Filled.Warning, contentDescription = null, Modifier.size(16.dp))
                }
                Text(label, fontWeight = FontWeight.SemiBold)
            }
        }
    }
}
