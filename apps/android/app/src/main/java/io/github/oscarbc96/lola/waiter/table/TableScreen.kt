package io.github.oscarbc96.lola.waiter.table

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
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
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.SectionView
import io.github.oscarbc96.lola.core.SendState
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.TableView
import io.github.oscarbc96.lola.core.TileStatus
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.core.UnitView
import io.github.oscarbc96.lola.refusalText
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.ui.AllergenIcon
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.AllergyBar
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.courseName
import io.github.oscarbc96.lola.waiter.detail
import io.github.oscarbc96.lola.waiter.order.AllergySheet
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** A little more than the time the core lets a march be undone. */
private const val UNDO_GONE = 5_100L

internal val Amber = Color(0xFFFFC247)
private val Green = Color(0xFF0A6847)
internal val Dark = Color(0xFF13201B)
private val Grey = Color(0xFFD5DDD9)

/** Units that read the same are one line. */
private typealias Line = List<UnitView>

/** What a table has ordered by section, marching, another round and moving it. */
@Composable
internal fun TableScreen(
    repository: LolaRepository,
    table: String,
    banner: String?,
    onBack: () -> Unit,
    onOrder: () -> Unit,
    onMove: (Action) -> Unit,
    onRepeat: () -> Unit,
    onBill: (String) -> Unit,
) {
    val flow = remember(table) { repository.table(table) }
    val view by flow.collectOnMain()
    var moving by remember { mutableStateOf(false) }
    var changing by remember { mutableStateOf(false) }
    // The line whose choices are open, by its first unit.
    var picked by remember { mutableStateOf<String?>(null) }
    var asking by remember { mutableStateOf<Asking?>(null) }
    var refused by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()

    suspend fun act(action: Action) {
        val result = repository.act(action)
        if (result is ActResult.Refused) refused = repository.text(refusalText(result.refusal))
    }

    fun run(vararg actions: Action) {
        picked = null
        asking = null
        scope.launch {
            refused = null
            actions.forEach { act(it) }
        }
    }

    // The section is made and the line goes into it in one go.
    fun toNewSection(line: Line, course: Course, march: Boolean = false) {
        picked = null
        asking = null
        val shown = view ?: return
        val sitting = shown.sitting ?: return
        val before = shown.sections.map { it.id }
        scope.launch {
            refused = null
            act(Action.AddSection(sitting, course))
            repository.refresh()
            val added = repository.core().table(table)?.sections?.firstOrNull { it.id !in before } ?: return@launch
            line.forEach { act(Action.MoveUnit(sitting, it.unit, added.id)) }
            if (march) act(Action.March(sitting, added.id))
        }
    }

    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.testTag("table-screen"),
            bottomBar = {
                Column(
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    view?.let { MarchBar(repository, it, ::run) }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        view?.sitting?.let { sitting ->
                            Choice(
                                repository.text("bill-button"),
                                { onBill(sitting) },
                                Modifier.testTag("table-bill"),
                                height = 60,
                            )
                        }
                        Choice(
                            repository.text("add"),
                            onOrder,
                            Modifier.weight(1f).testTag("table-add"),
                            primary = true,
                            height = 60,
                        )
                    }
                }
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
                (refused ?: banner)?.let { ConnectionBanner(it) }
                if (shown == null) return@Column
                AllergyBar(repository, shown.shownAllergies) { changing = true }
                if (shown.send == SendState.UNSENT) {
                    Box(Modifier.testTag("unsent")) { ConnectionBanner(repository.text("order-unsent")) }
                }
                if (shown.now.isEmpty() && shown.sections.all { it.units.isEmpty() }) {
                    Text(repository.text("table-empty"))
                }
                Ordered(
                    repository,
                    shown,
                    onPick = { picked = it.first().unit },
                    onNew = { toNewSection(it, Course.EXTRA) },
                    onGone = { refused = repository.text("move-gone", "section" to it) },
                    run = { run(it) },
                )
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
        val shown = view
        val line = shown?.let { found -> (listOf(found.now) + found.sections.map { it.units }).flatMap(::lines) }
            ?.firstOrNull { units -> units.any { it.unit == picked } }
        if (shown != null && line != null) {
            UnitSheet(repository, shown, line, onClose = { picked = null }, ask = {
                picked = null
                asking = it
            }, run = ::run, toNew = { units, course -> toNewSection(units, course) }, alone = {
                toNewSection(it, Course.EXTRA, march = true)
            })
        }
        asking?.let {
            Confirm(repository, it.title, it.text, it.yes, onBack = { asking = null }) {
                asking = null
                it.run()
            }
        }
        if (changing) {
            AllergySheet(
                repository,
                table,
                view?.name.orEmpty(),
                view?.sitting,
                view?.shownAllergies,
            ) { changing = false }
        }
    }
}

/** What waits for a yes. */
private class Asking(val title: String, val text: String, val yes: String, val run: () -> Unit)

private fun lines(units: List<UnitView>): List<Line> = units
    .groupBy {
        listOf(
            it.name, it.choices, it.removed, it.note, it.state, it.send, it.station,
            it.menu, it.canCancel, it.canMove, it.clashLabel,
        )
    }
    .values
    .toList()

private fun LolaRepository.about(line: Line): String {
    val unit = line.first()
    val persons = line.mapNotNull { it.menuPerson?.toInt() }.sorted()
    val state = when (unit.state) {
        UnitState.PREPARING -> "line-preparing"
        UnitState.READY -> "line-ready"
        UnitState.SERVED -> "line-served"
        else -> null
    }
    return listOfNotNull(
        detail(unit.choices, unit.removed, unit.note),
        if (persons.isEmpty()) null else text("menu-persons", "numbers" to persons.joinToString()),
        state?.let { text(it) },
    ).filter { it.isNotEmpty() }.joinToString(". ")
}

/** The drinks that go at once and the sections, each with where it stands. */
@Composable
private fun Ordered(
    repository: LolaRepository,
    view: TableView,
    onPick: (Line) -> Unit,
    onNew: (Line) -> Unit,
    onGone: (String) -> Unit,
    run: (Action) -> Unit,
) {
    val sitting = view.sitting ?: return
    val titles = repository.titles(view.sections)
    val next = view.sections.firstOrNull { it.waits() }
    // Sections with nothing are only worth showing while something can go in them.
    val sections = view.sections.filter { it.units.isNotEmpty() || (it.course == Course.EXTRA && next != null) }
    val groups = buildList {
        if (view.now.isNotEmpty()) {
            add(
                Group("now", "section-now", repository.courseName(null), lines(view.now)) {
                    Tag(repository, view.now, null, false)
                },
            )
        }
        sections.forEach { section ->
            add(
                Group(
                    section.id,
                    "section-${key(section.course)}",
                    titles.getValue(section.id),
                    lines(section.units),
                    empty = repository.text("section-empty"),
                ) { Tag(repository, section.units, section, section.id == next?.id) },
            )
        }
    }
    SectionList(
        groups,
        id = { it.first().unit },
        name = { it.first().name },
        grip = { line ->
            val unit = line.first()
            if (unit.canMove && unit.state == UnitState.WAITING) {
                repository.text("move-grip", "name" to unit.name)
            } else {
                null
            }
        },
        onGrip = onPick,
        onMove = { line, to ->
            val takes = line.first().targets.any { it.section == to }
            // Every drop is answered: a move, or why not.
            when {
                to == NEW_SECTION -> onNew(line)
                to == "now" -> line.forEach { run(Action.MoveUnit(sitting, it.unit, null)) }
                takes -> line.forEach { run(Action.MoveUnit(sitting, it.unit, to)) }
                else -> onGone(titles.getValue(to))
            }
        },
        newSection = if (next != null) repository.text("section-new") else null,
        newSectionDrop = repository.text("section-new-drop"),
        onNewSection = { run(Action.AddSection(sitting, Course.EXTRA)) },
    ) { line -> UnitRow(repository, line, onPick = { onPick(line) }, run = run) }
}

private fun SectionView.waits() = units.any { it.state == UnitState.WAITING }

/** Where a section stands, in words. */
@Composable
private fun Tag(repository: LolaRepository, units: List<UnitView>, section: SectionView?, next: Boolean) {
    val (label, color) = when {
        units.isEmpty() -> "section-empty-tag" to Grey
        units.any { it.state == UnitState.READY } -> "table-ready" to Amber
        next -> "section-next" to Amber
        section?.waits() == true -> "section-wait" to Grey
        units.any { it.send == SendState.UNSENT } -> "section-unsent" to Amber
        units.all { it.state == UnitState.SERVED } -> "section-served" to Grey
        units.all { it.station == Station.BAR } -> "section-at-bar" to Green
        else -> "section-at-kitchen" to Green
    }
    Pill(repository.text(label), color)
}

@Composable
internal fun Pill(text: String, color: Color) {
    Surface(
        shape = RoundedCornerShape(8.dp),
        color = color,
        contentColor = if (color == Green) Color.White else Dark,
    ) {
        Text(text, Modifier.padding(horizontal = 8.dp, vertical = 2.dp), fontSize = 14.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun RowScope.UnitRow(repository: LolaRepository, line: Line, onPick: () -> Unit, run: (Action) -> Unit) {
    val unit = line.first()
    val changes = unit.canMove || unit.canCancel
    val ready = line.filter { it.canServe }
    Row(
        Modifier
            .weight(1f)
            .testTag("unit-row")
            .clickable(enabled = changes, onClick = onPick)
            .heightIn(min = LolaMinTouchTarget)
            .semantics(mergeDescendants = true) {}
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text("${line.size}", Modifier.width(24.dp), fontSize = 21.sp, fontWeight = FontWeight.Bold)
        Column(Modifier.weight(1f)) {
            Text(
                unit.name,
                fontSize = 18.sp,
                fontWeight = FontWeight.SemiBold,
                textDecoration = if (unit.state == UnitState.CANCELLED) TextDecoration.LineThrough else null,
            )
            val about = repository.about(line)
            if (about.isNotEmpty()) Text(about, fontSize = 15.sp)
            unit.clashLabel?.let { ClashLine(it, unit.clashAllergens) }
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
        if (ready.isEmpty() && changes) Underlined(repository.text("line-change"))
    }
    if (ready.isNotEmpty()) {
        Underlined(
            repository.text("line-serve"),
            Modifier
                .clickable { ready.forEach { run(Action.MarkServed(it.sitting, it.unit)) } }
                .heightIn(min = LolaMinTouchTarget)
                .padding(12.dp),
        )
    }
}

/** The allergy of the table this dish clashes with, by icon and name. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ClashLine(label: String, allergens: List<Allergen>) {
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        if (allergens.isEmpty()) Icon(Icons.Filled.Warning, contentDescription = null, tint = Danger)
        allergens.forEach { AllergenIcon(it, 22.dp) }
        Text(label, color = Danger, fontSize = 15.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun Underlined(text: String, modifier: Modifier = Modifier) {
    Text(text, modifier, fontWeight = FontWeight.SemiBold, textDecoration = TextDecoration.Underline)
}

@Composable
private fun UnitSheet(
    repository: LolaRepository,
    view: TableView,
    line: Line,
    onClose: () -> Unit,
    ask: (Asking) -> Unit,
    run: (Array<out Action>) -> Unit,
    toNew: (Line, Course) -> Unit,
    /** Sends the line out in a section of its own. */
    alone: (Line) -> Unit,
) {
    val sitting = view.sitting ?: return
    val unit = line.first()
    val titles = repository.titles(view.sections)
    val here = view.sections.firstOrNull { section -> section.units.any { it.unit == unit.unit } }
    val bar = unit.station == Station.BAR

    // Every place offered makes it wait: for a dish somebody is making, that
    // is asked first.
    fun hold(then: () -> Unit) {
        if (unit.confirmCancel) {
            ask(
                Asking(
                    repository.text("hold-ask", "name" to unit.name),
                    repository.text(if (bar) "cancel-preparing-bar" else "cancel-preparing"),
                    repository.text("hold-yes"),
                    then,
                ),
            )
        } else {
            then()
        }
    }

    val targets = buildList {
        if (!unit.canMove) return@buildList
        if (bar && here != null) {
            add(
                Target("move-now", repository.text("move-now")) {
                    run(line.map { Action.MoveUnit(sitting, it.unit, null) }.toTypedArray())
                },
            )
        }
        unit.targets.forEach { target ->
            val section = target.section
            val label = section?.let { titles.getValue(it) } ?: repository.courseName(target.course)
            add(
                Target("move-${key(target.course)}", label) {
                    hold {
                        if (section == null) {
                            toNew(line, target.course)
                        } else {
                            run(line.map { Action.MoveUnit(sitting, it.unit, section) }.toTypedArray())
                        }
                    }
                },
            )
        }
        add(Target("move-new", repository.text("move-new")) { hold { toNew(line, Course.EXTRA) } })
    }

    fun cancel(tag: String, label: String, units: Line) = Cancel(tag, label) {
        val actions = units.map { Action.CancelUnit(sitting, it.unit) }
        val hard = units.firstOrNull { it.confirmCancel }
        if (hard == null) {
            run(actions.toTypedArray())
        } else {
            val why = when {
                hard.state == UnitState.READY -> "cancel-ready"
                bar -> "cancel-preparing-bar"
                else -> "cancel-preparing"
            }
            ask(
                Asking(
                    repository.text("cancel-ask", "count" to units.size.toString(), "name" to unit.name),
                    repository.text(why),
                    repository.text("cancel-yes"),
                ) { run(actions.toTypedArray()) },
            )
        }
    }

    val cancellable = line.filter { it.canCancel }
    val cancels = buildList {
        if (cancellable.isEmpty()) return@buildList
        val one = if (cancellable.size > 1) "cancel-one-of" else "cancel-one"
        add(cancel("cancel-one", repository.text(one), cancellable.takeLast(1)))
        if (cancellable.size > 1) {
            val all = repository.text("cancel-all", "count" to cancellable.size.toString())
            add(cancel("cancel-all", all, cancellable))
        }
    }

    val info = when {
        unit.state == UnitState.WAITING && here != null ->
            repository.text("move-info-waiting", "section" to titles.getValue(here.id))
        unit.send != SendState.SENT -> repository.text("move-info-unsent")
        bar -> repository.text("move-info-bar")
        else -> repository.text("move-info-kitchen")
    }
    val title = if (line.size > 1) "${line.size} ${unit.name}" else unit.name
    val now = unit.sendNow?.let { section ->
        Target("send-now", repository.text("send-now")) {
            run(line.map { Action.MoveUnit(sitting, it.unit, section) }.toTypedArray())
        }
    } ?: here?.takeIf { !bar && unit.canMove && unit.state == UnitState.WAITING }?.let { section ->
        // Nothing has gone out to join: its section does, or it goes alone.
        Target("send-now", repository.text("send-now")) {
            if (section.units.size == line.size) run(arrayOf(Action.March(sitting, section.id))) else alone(line)
        }
    }
    MoveSheet(repository, title, info, targets, cancels, now, onClose)
    // Marched while open: the choices above are read again from the view.
    LaunchedEffect(line.isEmpty()) { if (line.isEmpty()) onClose() }
}

/** Marching the next section, or taking the march back for five seconds. */
@Composable
private fun MarchBar(repository: LolaRepository, view: TableView, run: (Array<out Action>) -> Unit) {
    val sitting = view.sitting ?: return
    val undo = view.sections.firstOrNull { it.canUndo }
    val march = view.sections.firstOrNull { it.canMarch }
    LaunchedEffect(undo?.id) {
        if (undo != null) {
            delay(UNDO_GONE)
            repository.refresh()
        }
    }
    when {
        undo != null -> Wide(
            repository.text("march-undo", "section" to repository.marchName(undo.course)),
            Dark,
            Color.White,
            "undo-march",
        ) { run(arrayOf(Action.UndoMarch(sitting, undo.id))) }

        march != null ->
            Wide(repository.text("march"), Amber, Dark, "march") {
                run(arrayOf(Action.March(sitting, march.id)))
            }
    }
}

@Composable
internal fun Wide(text: String, color: Color, content: Color, tag: String, onClick: () -> Unit) {
    Surface(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().testTag(tag),
        shape = RoundedCornerShape(12.dp),
        color = color,
        contentColor = content,
    ) {
        Box(Modifier.padding(20.dp), contentAlignment = Alignment.Center) {
            Text(text, fontSize = 20.sp, fontWeight = FontWeight.Bold)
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
