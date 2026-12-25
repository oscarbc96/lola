package io.github.oscarbc96.lola.waiter.tables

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
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import io.github.oscarbc96.lola.waiter.serve.Serving
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.TableKind
import io.github.oscarbc96.lola.core.TableTile
import io.github.oscarbc96.lola.core.TileStatus
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.TableTile
import io.github.oscarbc96.lola.ui.collectOnMain

private const val COLUMNS = 5

/** Every table by zone, with its state in words. */
@Composable
internal fun TablesScreen(
    repository: LolaRepository,
    banner: String?,
    who: @Composable () -> Unit = {},
    onServe: () -> Unit = {},
    onOpen: (TableTile) -> Unit,
) {
    val view by repository.tables.collectOnMain()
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
            ServeButton(repository, onServe)
            tables.groupBy { it.kind }.forEach { (kind, zone) -> Zone(repository, kind, zone, onOpen) }
        }
    }
}

/** Which tables have something ready, only while one has. */
@Composable
private fun ServeButton(repository: LolaRepository, onClick: () -> Unit) {
    val view by repository.serve.collectOnMain()
    val pending by Serving.pending.collectOnMain()
    val names = Serving.left(view?.items.orEmpty(), pending).map { it.tableName }.distinct()
    if (names.isEmpty()) return
    Surface(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().heightIn(min = 56.dp).testTag("per-portar"),
        shape = RoundedCornerShape(12.dp),
        color = Color(0xFFFFC247),
        contentColor = Color(0xFF13201B),
    ) {
        Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(
                repository.text("serve-banner", "count" to names.size.toString(), "tables" to names.joinToString()),
                Modifier.weight(1f),
                fontSize = 18.sp,
                fontWeight = FontWeight.Bold,
            )
            Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null)
        }
    }
}

@Composable
private fun Zone(
    repository: LolaRepository,
    kind: TableKind,
    tables: List<TableTile>,
    onOpen: (TableTile) -> Unit,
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
    // Large text needs wider tables: the state must not break in the middle of a word.
    val columns = (COLUMNS / LocalDensity.current.fontScale).toInt().coerceIn(2, COLUMNS)
    tables.chunked(columns).forEach { row ->
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            row.forEach { TableTile(it, onClick = { onOpen(it) }, Modifier.weight(1f)) }
            repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
        }
    }
}
