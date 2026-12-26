package io.github.oscarbc96.lola.station

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Refusal
import io.github.oscarbc96.lola.ui.TableChangedDialog
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ArticleTile
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.PendingTable
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.TableKind
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.waiter.order.BarButton
import kotlinx.coroutines.launch

/** What is left to charge, and the way to the orders of the bar table. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun PendingSection(
    repository: LolaRepository,
    modifier: Modifier,
    onBarOrder: () -> Unit,
    onBill: (String) -> Unit,
) {
    val view by repository.pending.collectAsState()
    val scope = rememberCoroutineScope()
    var chosen by rememberSaveable { mutableStateOf<String?>(null) }
    var asking by rememberSaveable { mutableStateOf(false) }
    // The last one charged, to take it back.
    var closed by rememberSaveable { mutableStateOf<String?>(null) }
    var closedTitle by rememberSaveable { mutableStateOf("") }
    val tables = view?.tables.orEmpty()

    fun close(table: PendingTable) {
        asking = false
        chosen = null
        scope.launch {
            if (repository.act(Action.Charge(table.sitting)) !is ActResult.Refused) {
                closed = table.sitting
                closedTitle = table.title
            }
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Button(onClick = onBarOrder, modifier = modifier.testTag("bar-order-open")) {
            Text(repository.text("bar-order"), fontSize = 18.sp)
        }
        Heading(repository.text("pending-title"))
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            tables.forEach { table ->
                Surface(
                    onClick = { chosen = table.sitting },
                    modifier = Modifier.width(220.dp).testTag("pending-${table.tableName}"),
                    shape = RoundedCornerShape(12.dp),
                    color = if (chosen == table.sitting) {
                        LolaThemeTokens.colors.outline
                    } else {
                        LolaThemeTokens.colors.surface
                    },
                ) {
                    Column(Modifier.padding(12.dp)) {
                        Text(table.title, fontSize = 22.sp, fontWeight = FontWeight.Bold)
                        Text(repository.money(table.due), fontSize = 20.sp)
                        Text(table.stateLabel, fontSize = 15.sp)
                    }
                }
            }
        }
        val table = tables.firstOrNull { it.sitting == chosen }
        if (table != null) {
            Text(
                repository.text(
                    "pending-bill",
                    "table" to table.title,
                    "total" to repository.money(table.total),
                    "paid" to repository.money(table.paid),
                ),
                fontSize = 18.sp,
            )
            if (!table.canCharge) {
                val online = repository.connection.collectAsState().value?.link ==
                    LinkState.ONLINE
                Text(repository.text(if (online) "pending-unpriced" else "pending-offline"))
            }
            // Split, part by part or with its special orders priced.
            TextButton(
                onClick = { onBill(table.sitting) },
                modifier = Modifier.heightIn(min = 48.dp).testTag("pending-bill-open"),
            ) { Text(repository.text("bill-button"), fontSize = 18.sp) }
            Button(
                onClick = { if (table.unserved || table.unsent) asking = true else close(table) },
                enabled = table.canCharge,
                modifier = modifier.testTag("pending-close"),
            ) {
                Text(
                    repository.text("pending-charge", "amount" to repository.money(table.due)),
                    fontSize = 18.sp,
                )
            }
            if (asking) {
                AlertDialog(
                    onDismissRequest = { asking = false },
                    text = {
                        Column {
                            if (table.unsent) Text(repository.text("bill-unsent"), fontSize = 18.sp)
                            if (table.unserved) Text(repository.text("pending-unserved"), fontSize = 18.sp)
                        }
                    },
                    confirmButton = {
                        Button(
                            onClick = { close(table) },
                            modifier = Modifier.testTag("pending-confirm"),
                        ) { Text(repository.text("pending-charge", "amount" to repository.money(table.due))) }
                    },
                    dismissButton = {
                        TextButton(onClick = { asking = false }) { Text(repository.text("back")) }
                    },
                )
            }
        }
        closed?.let { sitting ->
            TextButton(
                onClick = {
                    scope.launch {
                        val undone = repository.act(Action.UndoCharge(sitting))
                        // Offline it can be tried again.
                        if ((undone as? ActResult.Refused)?.refusal != Refusal.Offline) closed = null
                    }
                },
                modifier = Modifier.heightIn(min = 48.dp).testTag("pending-undo"),
            ) { Text(repository.text("pending-undo", "table" to closedTitle)) }
        }
    }
}

/** The bar order when administration has not added the bar table. */
@Composable
private fun NoBarTable(repository: LolaRepository, modifier: Modifier, onDone: () -> Unit) {
    Column(modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Text(repository.text("bar-order"), fontSize = 30.sp, fontWeight = FontWeight.Bold)
        Text(
            repository.text("bar-no-table"),
            Modifier.testTag("bar-no-table"),
            fontSize = 20.sp,
        )
        Button(onClick = onDone, modifier = Modifier.heightIn(min = 56.dp).testTag("bar-close")) {
            Icon(Icons.Filled.Close, contentDescription = null)
            Text(repository.text("close"))
        }
    }
}

/** An order for the customers at the bar. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun BarOrder(repository: LolaRepository, modifier: Modifier, onDone: () -> Unit) {
    BackHandler(onBack = onDone)
    val tables by repository.tables.collectAsState()
    val loaded = tables ?: return
    val table = loaded.tables.firstOrNull { it.kind == TableKind.BAR }?.id
    if (table == null) {
        NoBarTable(repository, modifier, onDone)
        return
    }
    val menu by remember(table) { repository.menu(table) }.collectAsState()
    val draft by remember(table) { repository.draft(table) }.collectAsState()
    val articles by repository.adminArticles.collectAsState()
    val scope = rememberCoroutineScope()
    // An article that asks for a choice first, and what is chosen so far.
    var choosing by remember { mutableStateOf<ArticleTile?>(null) }
    var choices by remember { mutableStateOf(emptyList<String>()) }
    // The core would not send without asking first.
    var changed by remember { mutableStateOf(false) }

    suspend fun send() {
        val result = repository.act(Action.SendDraft(table, Release.ALL))
        if ((result as? ActResult.Refused)?.refusal == Refusal.TableChanged) changed = true else onDone()
    }

    fun add(article: String, chosen: List<String>) {
        choosing = null
        scope.launch {
            repository.act(Action.DraftAdd(table, article, chosen, emptyList(), ""))
        }
    }

    val lines = draft?.lines.orEmpty()
    // On a phone, whether the order is shown in the place of the articles.
    var reviewing by rememberSaveable { mutableStateOf(false) }
    // An order with nothing left in it has nothing to look at.
    val empty = draft?.lines?.isEmpty() == true
    LaunchedEffect(empty) { if (empty) reviewing = false }
    val menuScroll = rememberScrollState()
    val orderScroll = rememberScrollState()

    val heading = @Composable { lineHeight: TextUnit ->
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                repository.text("bar-order"),
                Modifier.weight(1f),
                fontSize = 30.sp,
                fontWeight = FontWeight.Bold,
                lineHeight = lineHeight,
            )
            TextButton(
                onClick = onDone,
                modifier = Modifier.heightIn(min = 56.dp).testTag("bar-order-close"),
            ) {
                Icon(Icons.Filled.Close, contentDescription = null)
                Text(repository.text("close"))
            }
        }
    }
    val categories = @Composable { width: Modifier ->
        menu?.categories.orEmpty().forEach { category ->
            Text(category.name, fontSize = 20.sp, fontWeight = FontWeight.Bold)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                category.articles.forEach { tile ->
                    Surface(
                        onClick = {
                            if (tile.needsChoice) {
                                choices = emptyList()
                                choosing = tile
                            } else {
                                add(tile.id, emptyList())
                            }
                        },
                        enabled = tile.availability != Availability.SoldOut,
                        modifier = width
                            .heightIn(min = 72.dp)
                            .testTag("bar-article-${tile.id}"),
                        shape = RoundedCornerShape(10.dp),
                        color = LolaThemeTokens.colors.surface,
                    ) {
                        Column(Modifier.padding(10.dp)) {
                            Text(tile.name, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
                            Text(
                                if (tile.availability == Availability.SoldOut) {
                                    repository.text("sold-out")
                                } else {
                                    repository.money(tile.price)
                                },
                            )
                        }
                    }
                }
            }
        }
    }
    val order = @Composable {
        lines.forEach { line ->
            Surface(
                onClick = {
                    scope.launch { repository.act(Action.DraftRemove(table, line.unit)) }
                },
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp).testTag("bar-draft-line"),
                shape = RoundedCornerShape(10.dp),
                color = LolaThemeTokens.colors.surface,
            ) {
                Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        (listOf(line.name) + line.choices).joinToString(),
                        Modifier.weight(1f),
                        fontSize = 18.sp,
                    )
                    Icon(Icons.Filled.Close, contentDescription = repository.text("undo"))
                }
            }
        }
    }

    // By the width there is, as the board.
    BoxWithConstraints(modifier.testTag("bar-order")) {
        if (maxWidth < NARROW) {
            // The articles take the whole width; the order is one tap away.
            BackHandler(enabled = reviewing) { reviewing = false }
            Column {
                Column(
                    Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .verticalScroll(if (reviewing) orderScroll else menuScroll)
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    heading(1.2.em)
                    if (reviewing) order() else categories(Modifier.fillMaxWidth())
                }
                Row(
                    Modifier.padding(horizontal = 16.dp, vertical = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    val colors = LolaThemeTokens.colors
                    val some = lines.isNotEmpty()
                    BarButton(
                        // With the order shown, the button goes back to the articles.
                        if (reviewing) {
                            repository.text("review-add")
                        } else if (some) {
                            repository.text("review-count", "count" to lines.size.toString()) +
                                " · " + repository.money(draft?.total ?: 0)
                        } else {
                            repository.text("review")
                        },
                        { reviewing = !reviewing },
                        Modifier.weight(1f).testTag("bar-order-review"),
                        enabled = some,
                        background = colors.disabled,
                        content = if (some) colors.ink else colors.onDisabled,
                        size = 19,
                    )
                    val canSend = draft?.canSend == true
                    BarButton(
                        repository.text("bar-send"),
                        { scope.launch { send() } },
                        Modifier.weight(1f).testTag("bar-order-send"),
                        enabled = canSend,
                        background = if (canSend) colors.primary else colors.disabled,
                        content = if (canSend) colors.onPrimary else colors.onDisabled,
                        size = 22,
                    )
                }
            }
        } else {
            Row {
                Column(
                    Modifier.weight(1f).verticalScroll(menuScroll).padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    heading(TextUnit.Unspecified)
                    categories(Modifier.width(200.dp))
                }
                Column(
                    Modifier.width(280.dp).verticalScroll(orderScroll).padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    order()
                    Button(
                        onClick = {
                            scope.launch { send() }
                        },
                        enabled = draft?.canSend == true,
                        modifier = Modifier.fillMaxWidth().heightIn(min = 60.dp).testTag("bar-order-send"),
                    ) { Text(repository.text("bar-send"), fontSize = 18.sp) }
                }
            }
        }
    }
    if (changed) {
        TableChangedDialog(
            repository,
            onSend = {
                changed = false
                scope.launch {
                    repository.act(Action.DraftKeep(table))
                    send()
                }
            },
            onDiscard = {
                changed = false
                repository.tap(Action.DraftClear(table))
            },
            onDismiss = { changed = false },
        )
    }
    choosing?.let { tile ->
        val variations = articles?.firstOrNull { it.id == tile.id }?.variations.orEmpty()
            .filter { it.required }
        // One required choice after another.
        variations.getOrNull(choices.size)?.let { variation ->
            AlertDialog(
                onDismissRequest = { choosing = null },
                title = { Text(variation.name) },
                text = {
                    Column {
                        variation.options.forEach { option ->
                            TextButton(
                                onClick = {
                                    choices = choices + option.name
                                    if (choices.size == variations.size) add(tile.id, choices)
                                },
                                modifier = Modifier.heightIn(min = 56.dp),
                            ) { Text(option.name, fontSize = 18.sp) }
                        }
                    }
                },
                confirmButton = {},
            )
        }
    }
}
