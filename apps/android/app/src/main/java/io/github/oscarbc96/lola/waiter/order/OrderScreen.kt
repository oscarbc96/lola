package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ArticleTile as Tile
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.DraftLineView
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.ui.ArticleTile
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.AllergyBar
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.warning
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.flowOf

private const val MENU_TAB = "\u0000menu"

/** Where the menu tab goes among the categories: after what is asked for first. */
private const val MENU_AT = 2

private sealed interface Panel {
    data class Options(val article: String) : Panel
    data object Special : Panel
    data object Allergies : Panel
}

/** Writing the order of a table: one tap adds, a long press opens the options. */
@Composable
internal fun OrderScreen(
    repository: LolaRepository,
    table: String,
    banner: String?,
    tab: String?,
    onTab: (String) -> Unit,
    onBack: () -> Unit,
    onReview: () -> Unit,
    onSend: (Action) -> Unit,
) {
    val view by remember(table) { repository.table(table) }.collectOnMain()
    val menu by remember(table) { repository.menu(table) }.collectOnMain()
    val draft by remember(table) { repository.draft(table) }.collectOnMain()
    var panel by remember { mutableStateOf<Panel?>(null) }
    var searching by rememberSaveable { mutableStateOf(false) }
    var query by rememberSaveable { mutableStateOf("") }
    val found by remember(table, query, searching) {
        if (searching) repository.search(table, query) else flowOf(emptyList())
    }.collectAsState(emptyList(), Dispatchers.Main.immediate)

    val categories = menu?.categories.orEmpty()
    val menus = menu?.menus.orEmpty()
    val tabs = categories.map { it.name }.toMutableList()
    if (menus.isNotEmpty()) tabs.add(minOf(MENU_AT, tabs.size), MENU_TAB)
    val current = tab?.takeIf { it in tabs } ?: tabs.firstOrNull()
    val lines = draft?.lines.orEmpty()
    val allergies = draft?.shownAllergies

    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.imePadding(),
            bottomBar = {
                Column(Modifier.navigationBarsPadding()) {
                    if (!searching) {
                        Tabs(repository, tabs, current, onTab)
                    }
                    Row(
                        Modifier.padding(12.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Choice(
                            if (lines.isEmpty()) {
                                repository.text("review")
                            } else {
                                repository.text("review-count", "count" to lines.size.toString())
                            },
                            onReview,
                            Modifier.weight(1f).testTag("review"),
                            enabled = lines.isNotEmpty(),
                            height = 60,
                        )
                        Choice(
                            repository.text("send"),
                            { onSend(Action.SendDraft(table, Release.FIRST)) },
                            Modifier.weight(1.4f).testTag("send"),
                            enabled = draft?.canSend == true,
                            primary = true,
                            height = 60,
                        )
                    }
                }
            },
        ) { padding ->
            Column(
                Modifier.fillMaxSize().padding(padding).padding(horizontal = 12.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Header(
                    repository,
                    view?.let { repository.text("table-title", "name" to it.name) }.orEmpty(),
                    onBack,
                ) {
                    IconButton(onClick = { panel = Panel.Allergies }, Modifier.testTag("allergies")) {
                        Icon(Icons.Filled.Warning, repository.text("allergies"))
                    }
                    IconButton(
                        onClick = {
                            searching = !searching
                            query = ""
                        },
                        Modifier.testTag("search"),
                    ) {
                        Icon(Icons.Filled.Search, repository.text("search"))
                    }
                }
                banner?.let { ConnectionBanner(it) }
                AllergyBar(repository, allergies) { panel = Panel.Allergies }
                val open: (Tile) -> Unit = { panel = Panel.Options(it.id) }
                when {
                    searching -> {
                        val focus = remember { FocusRequester() }
                        LaunchedEffect(Unit) { focus.requestFocus() }
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            OutlinedTextField(
                                query,
                                { query = it },
                                Modifier.weight(1f).focusRequester(focus).testTag("search-field"),
                                placeholder = { Text(repository.text("search-hint")) },
                                singleLine = true,
                            )
                            Choice(
                                repository.text("close"),
                                { searching = false },
                                Modifier.padding(start = 8.dp),
                            )
                        }
                        if (query.isNotBlank() && found.isEmpty()) Text(repository.text("search-empty"))
                        Grid(repository, table, found, lines, open, special = null)
                    }

                    current == MENU_TAB -> MenuTab(repository, table, menus, lines)

                    else -> Grid(
                        repository,
                        table,
                        categories.find { it.name == current }?.articles.orEmpty(),
                        lines,
                        open,
                        special = { panel = Panel.Special },
                    )
                }
            }
        }
        val close: () -> Unit = { panel = null }
        when (val shown = panel) {
            is Panel.Options -> {
                val tile = (categories.flatMap { it.articles } + found).find { it.id == shown.article }
                if (tile != null) ArticleOptions(repository, table, tile, close)
            }

            Panel.Special -> SpecialSheet(repository, table, close)

            Panel.Allergies -> AllergySheet(
                repository,
                table,
                view?.name.orEmpty(),
                view?.sitting,
                allergies,
                close,
            )

            null -> {}
        }
    }
}

@Composable
private fun Tabs(
    repository: LolaRepository,
    tabs: List<String>,
    current: String?,
    onTab: (String) -> Unit,
) {
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 12.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        tabs.forEach { name ->
            val menu = name == MENU_TAB
            Choice(
                if (menu) repository.text("menu-tab") else name,
                { onTab(name) },
                Modifier.testTag(if (menu) "tab-menu" else "tab-$name"),
                chosen = name == current,
                height = 56,
            )
        }
    }
}

@Composable
private fun Grid(
    repository: LolaRepository,
    table: String,
    tiles: List<Tile>,
    lines: List<DraftLineView>,
    onOptions: (Tile) -> Unit,
    special: (() -> Unit)?,
) {
    // Not a lazy grid: a category is short and nothing may hide from a tap.
    Column(
        Modifier.fillMaxWidth().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        tiles.chunked(2).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach { tile ->
                    val own = lines.filter { it.article == tile.id && it.menu == null }
                    val soldOut = tile.availability is Availability.SoldOut
                    ArticleTile(
                        name = tile.name,
                        detail = detail(repository, tile),
                        onClick = {
                            when {
                                soldOut -> {}
                                tile.needsChoice -> onOptions(tile)
                                else -> repository.tap(
                                    Action.DraftAdd(table, tile.id, emptyList(), emptyList(), ""),
                                )
                            }
                        },
                        modifier = Modifier.weight(1f),
                        onLongClick = { onOptions(tile) },
                        enabled = !soldOut,
                        count = own.size,
                        warning = repository.warning(tile.clash),
                        clashing = tile.clashAllergens,
                        removeLabel = repository.text("remove-one"),
                        onRemove = { repository.tap(Action.DraftRemove(table, own.last().unit)) },
                    )
                }
                if (row.size == 1) Spacer(Modifier.weight(1f))
            }
        }
        if (special != null) {
            Choice(
                repository.text("special"),
                special,
                Modifier.fillMaxWidth().testTag("special"),
                height = 64,
            )
        }
        Spacer(Modifier.padding(4.dp))
    }
}

private fun detail(repository: LolaRepository, tile: Tile): String {
    val state = when (val left = tile.availability) {
        is Availability.SoldOut -> return repository.text("sold-out")
        is Availability.Left -> repository.text("left", "count" to left.count.toString())
        is Availability.Available -> null
    }
    val hint = when {
        tile.needsChoice -> repository.text("hint-choose")
        tile.variations.isNotEmpty() || tile.components.isNotEmpty() -> repository.text("hint-options")
        else -> null
    }
    return listOfNotNull(repository.money(tile.price), hint, state).joinToString(" · ")
}
