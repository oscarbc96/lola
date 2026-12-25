package io.github.oscarbc96.lola.admin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Table
import io.github.oscarbc96.lola.core.TableKind
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner

private const val COLUMNS = 5

/** How many tables each zone has, and the one of the bar. */
@Composable
internal fun TablesSection(repository: LolaRepository, saver: Saver, host: AdminHost) {
    val tables by repository.adminTables.collectAsState()
    val all = tables ?: return
    val add = { kind: TableKind ->
        val table = newTable(all, kind, repository.newId(), repository.text("zone-bar"))
        saver.write(listOf(Action.UpsertTable(table)))
    }
    val yes = repository.text("admin-remove")
    val text = repository.text("admin-table-remove-text")
    val remove = { table: Table, title: String ->
        host.confirm(
            Confirm(title, text, yes, danger = true) { saver.write(listOf(Action.RemoveTable(table.id))) },
        )
    }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        saver.problem?.let { ConnectionBanner(it) }
        // First: the bar takes no order until it has its table.
        val bar = lastTable(all, TableKind.BAR)
        Card {
            Text(repository.text("zone-bar"), fontSize = 22.sp, fontWeight = FontWeight.Bold)
            Text(repository.text("admin-bar-help"))
            if (bar == null) {
                Pill(
                    repository.text("admin-bar-add"),
                    { add(TableKind.BAR) },
                    Modifier.fillMaxWidth().testTag("bar-add"),
                    color = LolaThemeTokens.colors.primary,
                    content = LolaThemeTokens.colors.onPrimary,
                    enabled = !saver.busy,
                )
            } else {
                val title = repository.text("admin-bar-remove-title")
                Pill(
                    repository.text("admin-bar-remove"),
                    { remove(bar, title) },
                    Modifier.fillMaxWidth().testTag("bar-remove"),
                    enabled = !saver.busy,
                )
            }
        }
        Zone(repository, all, TableKind.INSIDE, "zone-inside", saver.busy, add, remove)
        Zone(repository, all, TableKind.TERRACE, "zone-terrace", saver.busy, add, remove)
    }
}

@Composable
private fun Zone(
    repository: LolaRepository,
    tables: List<Table>,
    kind: TableKind,
    nameId: String,
    busy: Boolean,
    add: (TableKind) -> Unit,
    remove: (Table, String) -> Unit,
) {
    val zone = tables.filter { it.kind == kind }
    val name = repository.text(nameId)
    val last = lastTable(tables, kind)
    val title = repository.text("admin-table-remove-title", "name" to last?.name.orEmpty())
    val more = repository.text("admin-table-add", "zone" to name)
    val less = repository.text("admin-table-remove", "zone" to name)
    Card {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(name, fontSize = 22.sp, fontWeight = FontWeight.Bold)
                Text(repository.text("admin-table-count", "count" to zone.size.toString()))
            }
            Pill(
                "−",
                { last?.let { remove(it, title) } },
                Modifier.testTag("table-remove-${kind.name}").semantics { contentDescription = less },
                enabled = !busy && last != null,
            )
            Pill(
                "+",
                { add(kind) },
                Modifier.testTag("table-add-${kind.name}").semantics { contentDescription = more },
                enabled = !busy,
            )
        }
        zone.chunked(COLUMNS).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach {
                    Surface(
                        Modifier.weight(1f).heightIn(min = 48.dp),
                        RoundedCornerShape(10.dp),
                        LolaThemeTokens.colors.ground,
                        LolaThemeTokens.colors.ink,
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Text(it.name, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
                repeat(COLUMNS - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}
