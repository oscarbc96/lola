package io.github.oscarbc96.lola.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.TableKind
import io.github.oscarbc96.lola.core.TableTile
import io.github.oscarbc96.lola.core.TileStatus
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.TableTile

private const val COLUMNS = 5

@Composable
internal fun TablesScreen(
    repository: LolaRepository,
    banner: String?,
    onOpen: (String) -> Unit,
    who: @Composable () -> Unit = {},
) {
    val view by repository.tables.collectAsState()
    val tables = view?.tables.orEmpty()
    Scaffold { padding ->
        // Not a lazy grid: a room has few tables and all of them are kept at hand.
        Column(
            Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    repository.text("tables-title"),
                    Modifier.weight(1f),
                    fontSize = 34.sp,
                    fontWeight = FontWeight.Bold,
                )
                who()
            }
            banner?.let { ConnectionBanner(it) }
            tables.groupBy { it.kind }.forEach { (kind, zone) -> Zone(repository, kind, zone, onOpen) }
        }
    }
}

@Composable
private fun Zone(
    repository: LolaRepository,
    kind: TableKind,
    tables: List<TableTile>,
    onOpen: (String) -> Unit,
) {
    val name = when (kind) {
        TableKind.INSIDE -> "zone-inside"
        TableKind.TERRACE -> "zone-terrace"
        TableKind.BAR -> "zone-bar"
    }
    val free = tables.count { it.status == TileStatus.FREE }
    Row(Modifier.fillMaxWidth().padding(top = 8.dp)) {
        Text(repository.text(name), Modifier.weight(1f), fontSize = 20.sp, fontWeight = FontWeight.Bold)
        Text(repository.text("zone-free", "count" to free.toString()))
    }
    tables.chunked(COLUMNS).forEach { row ->
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            row.forEach { TableTile(it, onClick = { onOpen(it.id) }, Modifier.weight(1f)) }
            repeat(COLUMNS - row.size) { Spacer(Modifier.weight(1f)) }
        }
    }
}
