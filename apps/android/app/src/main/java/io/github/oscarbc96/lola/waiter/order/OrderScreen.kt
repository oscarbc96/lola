package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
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
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Surface
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.sp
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
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ArticleTile as Tile
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.DraftLineView
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.theme.categoryTint
import io.github.oscarbc96.lola.ui.ArticleTile
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.ui.columns
import io.github.oscarbc96.lola.waiter.AllergyBar
import io.github.oscarbc96.lola.waiter.Header
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.flowOf

/** The height of a line in the tabs. */
private val TAB_LINE = 19.sp

/** The height of the mark over the tab that is open. */
private val TAB_MARK = 4.dp

/** The sizes of the name of a tab, in sp, from what it should be to the least that reads. */
private val TAB_SIZES = (32 downTo 22).map { it / 2f }

private const val MENU_TAB = "\u0000menu"

/** No category can have this name: it is the usual ones of all of them. */
private const val USUAL_TAB = "\u0000usual"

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
    val usual = menu?.usual.orEmpty()
    if (usual.isNotEmpty()) tabs.add(0, USUAL_TAB)
    val current = tab?.takeIf { it in tabs } ?: tabs.firstOrNull()
    val lines = draft?.lines.orEmpty()
    val allergies = draft?.shownAllergies

    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.imePadding(),
            bottomBar = {
                val colors = LolaThemeTokens.colors
                Column(Modifier.background(colors.surface).navigationBarsPadding()) {
                    if (!searching) {
                        Tabs(repository, tabs, current, onTab)
                    }
                    Row(
                        Modifier.padding(horizontal = 16.dp, vertical = 10.dp),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        val some = lines.isNotEmpty()
                        BarButton(
                            if (some) {
                                repository.text("review-count", "count" to lines.size.toString())
                            } else {
                                repository.text("review")
                            },
                            onReview,
                            Modifier.weight(1f).testTag("review"),
                            enabled = some,
                            background = colors.disabled,
                            content = if (some) colors.ink else colors.onDisabled,
                            size = 19,
                        )
                        val canSend = draft?.canSend == true
                        BarButton(
                            repository.text("send"),
                            { onSend(Action.SendDraft(table, Release.FIRST)) },
                            Modifier.weight(1.4f).testTag("send"),
                            enabled = canSend,
                            background = if (canSend) colors.primary else colors.disabled,
                            content = if (canSend) colors.onPrimary else colors.onDisabled,
                            size = 22,
                        )
                    }
                }
            },
        ) { padding ->
            Column(
                Modifier.fillMaxSize().padding(padding).padding(horizontal = 16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Header(
                    repository,
                    view?.let { repository.text("table-title", "name" to it.name) }.orEmpty(),
                    onBack,
                ) {
                    RoundAction(
                        Icons.Filled.Warning,
                        repository.text("allergies"),
                        Modifier.testTag("allergies"),
                    ) { panel = Panel.Allergies }
                    Spacer(Modifier.width(8.dp))
                    RoundAction(
                        Icons.Filled.Search,
                        repository.text("search"),
                        Modifier.testTag("search"),
                    ) {
                        searching = !searching
                        query = ""
                    }
                }
                banner?.let { ConnectionBanner(it) }
                AllergyBar(repository, allergies) { panel = Panel.Allergies }
                val open: (Tile) -> Unit = { panel = Panel.Options(it.id) }
                val tint: (Tile) -> Color? = { categoryTint(it.colour.toInt()) }
                when {
                    searching -> {
                        SearchField(repository, query, { query = it }) { searching = false }
                        if (query.isNotBlank() && found.isEmpty()) Text(repository.text("search-empty"))
                        Grid(repository, table, found, lines, tint, open, special = null)
                    }

                    current == MENU_TAB ->
                        MenuTab(repository, table, menus, lines, Modifier.weight(1f))

                    else -> Grid(
                        repository,
                        table,
                        if (current == USUAL_TAB) {
                            usual
                        } else {
                            categories.find { it.name == current }?.articles.orEmpty()
                        },
                        lines,
                        tint,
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

/** A button of the bar at the foot of an order, on a phone. */
@Composable
internal fun BarButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier,
    enabled: Boolean,
    background: Color,
    content: Color,
    size: Int,
) {
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = 60.dp),
        shape = RoundedCornerShape(12.dp),
        color = background,
        contentColor = content,
    ) {
        Box(Modifier.padding(horizontal = 8.dp), contentAlignment = Alignment.Center) {
            Text(text, fontSize = size.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
        }
    }
}

@Composable
private fun RoundAction(
    icon: ImageVector,
    label: String,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    IconButton(onClick, modifier.background(LolaThemeTokens.colors.chip, CircleShape)) {
        Icon(icon, label)
    }
}

@Composable
private fun SearchField(
    repository: LolaRepository,
    query: String,
    onQuery: (String) -> Unit,
    onClose: () -> Unit,
) {
    val colors = LolaThemeTokens.colors
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    val style = TextStyle(color = colors.ink, fontSize = 20.sp, fontWeight = FontWeight.SemiBold)
    Row(
        Modifier.height(IntrinsicSize.Min),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        BasicTextField(
            query,
            onQuery,
            Modifier.weight(1f).focusRequester(focus).testTag("search-field"),
            textStyle = style,
            singleLine = true,
            cursorBrush = SolidColor(colors.ink),
        ) { field ->
            val shape = RoundedCornerShape(10.dp)
            Box(
                Modifier
                    .heightIn(min = 52.dp)
                    .background(colors.surface, shape)
                    .border(2.dp, colors.ink, shape)
                    .padding(horizontal = 14.dp),
                contentAlignment = Alignment.CenterStart,
            ) {
                if (query.isEmpty()) {
                    Text(repository.text("search-hint"), style = style, color = colors.onDisabled)
                }
                field()
            }
        }
        Surface(
            onClick = onClose,
            modifier = Modifier.fillMaxHeight(),
            shape = RoundedCornerShape(10.dp),
            color = colors.chip,
            contentColor = colors.ink,
        ) {
            Box(Modifier.padding(horizontal = 14.dp), contentAlignment = Alignment.Center) {
                Text(repository.text("close"), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
            }
        }
    }
}

/** The categories, side by side and all in sight: none scrolls away. */
@Composable
private fun Tabs(
    repository: LolaRepository,
    tabs: List<String>,
    current: String?,
    onTab: (String) -> Unit,
) {
    val colors = LolaThemeTokens.colors
    // Room for a name of two lines. One line first and then twice: the system makes
    // big text grow less, so 38 sp are less than two lines of 19 sp.
    val lines = with(LocalDensity.current) { TAB_LINE.toDp() * 2 }
    Row(Modifier.fillMaxWidth().height(maxOf(56.dp, lines + 8.dp + TAB_MARK))) {
        tabs.forEach { name ->
            val menu = name == MENU_TAB
            val on = name == current
            Column(
                Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .selectable(selected = on, role = Role.Tab) { onTab(name) }
                    .testTag(
                        when (name) {
                            MENU_TAB -> "tab-menu"
                            USUAL_TAB -> "tab-usual"
                            else -> "tab-$name"
                        },
                    ),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Box(
                    Modifier
                        .fillMaxWidth()
                        .height(TAB_MARK)
                        .background(if (on) colors.primary else Color.Transparent),
                )
                val label = when (name) {
                    MENU_TAB -> repository.text("menu-tab")
                    USUAL_TAB -> repository.text("order-usual")
                    else -> name
                }
                TabName(label, on, Modifier.weight(1f).padding(horizontal = 2.dp))
            }
        }
    }
}

/**
 * The name of a tab in the largest size that reads whole: with six tabs or large
 * text it gets smaller. It looks at the width alone, the row has the height.
 */
@Composable
private fun TabName(label: String, on: Boolean, modifier: Modifier) {
    val style = LocalTextStyle.current.merge(
        fontWeight = if (on) FontWeight.Bold else FontWeight.Medium,
        lineHeight = TAB_LINE,
        textAlign = TextAlign.Center,
    )
    val measurer = rememberTextMeasurer()
    val most = if (' ' in label) 2 else 1
    BoxWithConstraints(modifier, contentAlignment = Alignment.Center) {
        val room = Constraints(maxWidth = constraints.maxWidth)
        val size = remember(label, style, room, measurer) {
            TAB_SIZES.firstOrNull { tried ->
                val sized = style.copy(fontSize = tried.sp)
                // One word never breaks in two.
                label.split(' ').all { measurer.measure(it, sized).size.width <= room.maxWidth } &&
                    measurer.measure(label, sized, constraints = room).lineCount <= most
            } ?: TAB_SIZES.last()
        }
        Text(label, style = style.copy(fontSize = size.sp), maxLines = most, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
private fun Grid(
    repository: LolaRepository,
    table: String,
    tiles: List<Tile>,
    lines: List<DraftLineView>,
    tint: (Tile) -> Color?,
    onOptions: (Tile) -> Unit,
    special: (() -> Unit)?,
) {
    // The special order is one more cell, after the last article.
    val cells: List<Tile?> = if (special == null) tiles else tiles + null
    // Not a lazy grid: a category is short and nothing may hide from a tap.
    Column(
        Modifier.fillMaxWidth().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        val across = columns(2)
        cells.chunked(across).forEach { row ->
            Row(
                Modifier.height(IntrinsicSize.Min),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                row.forEach { tile ->
                    if (tile == null) {
                        SpecialCell(repository.text("special"), special!!, Modifier.weight(1f))
                        return@forEach
                    }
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
                        modifier = Modifier.weight(1f).fillMaxHeight(),
                        tint = tint(tile),
                        onLongClick = { onOptions(tile) },
                        enabled = !soldOut,
                        count = own.size,
                        warning = tile.clashLabel,
                        clashing = tile.clashAllergens,
                        removeLabel = repository.text("remove-one"),
                        onRemove = { repository.tap(Action.DraftRemove(table, own.last().unit)) },
                    )
                }
                if (row.size < across) Spacer(Modifier.weight(1f))
            }
        }
        Spacer(Modifier.padding(4.dp))
    }
}

@Composable
private fun SpecialCell(text: String, onClick: () -> Unit, modifier: Modifier) {
    val colors = LolaThemeTokens.colors
    val dashes = colors.onDisabled
    Box(
        modifier
            .fillMaxHeight()
            .heightIn(min = 100.dp)
            .clip(RoundedCornerShape(12.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .drawBehind {
                val dash = PathEffect.dashPathEffect(floatArrayOf(6.dp.toPx(), 4.dp.toPx()))
                drawRoundRect(
                    dashes,
                    cornerRadius = CornerRadius(12.dp.toPx()),
                    style = Stroke(4.dp.toPx(), pathEffect = dash),
                )
            }
            .testTag("special")
            .padding(12.dp),
        contentAlignment = Alignment.CenterStart,
    ) {
        Text(text, fontSize = 19.sp, fontWeight = FontWeight.SemiBold, color = colors.ink)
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
