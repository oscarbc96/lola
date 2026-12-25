package io.github.oscarbc96.lola.waiter.review

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.graphics.Color
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.ReviewView
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.waiter.table.Group
import io.github.oscarbc96.lola.waiter.table.MoveSheet
import io.github.oscarbc96.lola.waiter.table.NEW_SECTION
import io.github.oscarbc96.lola.waiter.table.Pill
import io.github.oscarbc96.lola.waiter.table.SectionList
import io.github.oscarbc96.lola.waiter.table.Target
import io.github.oscarbc96.lola.waiter.table.key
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
import io.github.oscarbc96.lola.core.DraftLineView
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.AllergyBar
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.courseName
import io.github.oscarbc96.lola.waiter.order.AllergySheet
import io.github.oscarbc96.lola.waiter.detail
import io.github.oscarbc96.lola.waiter.warning

private val Amber = Color(0xFFFFC247)
private val Grey = Color(0xFFD5DDD9)

/** Where a new section goes: the first of these not yet in the order. */
private val NEW_COURSES = listOf(Course.EXTRA, Course.DESSERTS, Course.STARTERS, Course.FIRST, Course.MAINS)

/** Lines that say the same are one with a count. */
private typealias Line = List<DraftLineView>

/** The order before it goes, grouped as it will go out. */
@Composable
internal fun ReviewScreen(
    repository: LolaRepository,
    table: String,
    banner: String?,
    onBack: () -> Unit,
    onSend: (Action) -> Unit,
) {
    val view by remember(table) { repository.table(table) }.collectOnMain()
    val review by remember(table) { repository.review(table) }.collectOnMain()
    var changing by remember { mutableStateOf(false) }
    var together by rememberSaveable(table) { mutableStateOf(false) }
    var hold by rememberSaveable(table) { mutableStateOf(false) }
    // Sections asked for and still empty, by course.
    var added by rememberSaveable(table) { mutableStateOf("") }
    var picked by remember { mutableStateOf<String?>(null) }
    val courses = added.split(",").filter { it.isNotEmpty() }.map { Course.valueOf(it) }
    val used = review?.sections.orEmpty().mapNotNull { it.course }.toSet() + courses
    val free = NEW_COURSES.firstOrNull { it !in used }

    fun move(line: Line, course: Course?) {
        picked = null
        line.forEach { repository.tap(Action.DraftSetCourse(table, it.unit, course)) }
    }

    fun drop(line: Line, to: String) {
        when (to) {
            // Only drinks go out with no section.
            "now" -> if (line.first().station == Station.BAR) move(line, null)
            NEW_SECTION -> free?.let { move(line, it) }
            else -> move(line, Course.valueOf(to.uppercase()))
        }
    }

    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.testTag("review-screen"),
            bottomBar = {
                val release = when {
                    together -> Release.ALL
                    hold -> Release.HOLD
                    else -> Release.FIRST
                }
                Choice(
                    repository.text("send"),
                    { onSend(Action.SendDraft(table, release)) },
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(12.dp).testTag("send"),
                    enabled = review?.canSend == true,
                    primary = true,
                    height = 64,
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
                Header(
                    repository,
                    view?.let { repository.text("review-title", "name" to it.name) }.orEmpty(),
                    onBack,
                )
                banner?.let { ConnectionBanner(it) }
                val shown = review ?: return@Column
                AllergyBar(repository, shown.allergies) { changing = true }
                if (used.size > 1) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Choice(
                            repository.text("torns-per"),
                            { together = false },
                            Modifier.weight(1f).testTag("torns-per"),
                            chosen = !together,
                        )
                        Choice(
                            repository.text("torns-junt"),
                            { together = true },
                            Modifier.weight(1f).testTag("torns-junt"),
                            chosen = together,
                        )
                    }
                }
                SectionList(
                    groups(repository, shown, courses, together, hold, { hold = !hold }) { course ->
                        added = courses.filter { it != course }.joinToString(",") { it.name }
                    },
                    id = { it.first().unit },
                    name = { it.first().name },
                    grip = { repository.text("move-grip", "name" to it.first().name) },
                    onGrip = { picked = it.first().unit },
                    onMove = ::drop,
                    newSection = free?.let { repository.text("section-new") },
                    newSectionDrop = repository.text("section-new-drop"),
                    onNewSection = { free?.let { added = (courses + it).joinToString(",") { course -> course.name } } },
                ) { Line(repository, table, shown, it) }
                Choice(repository.text("review-add"), onBack, Modifier.fillMaxWidth())
            }
        }
        val line = review?.sections.orEmpty()
            .flatMap { lines(it.lines) }
            .firstOrNull { units -> units.any { it.unit == picked } }
        if (line != null) {
            val first = line.first()
            val targets = buildList {
                if (first.station == Station.BAR && first.course != null) {
                    add(Target("move-now", repository.text("move-now")) { move(line, null) })
                }
                Course.entries.filter { it != first.course }.forEach { course ->
                    add(Target("move-${key(course)}", repository.courseName(course)) { move(line, course) })
                }
            }
            MoveSheet(
                repository,
                if (line.size > 1) "${line.size} ${first.name}" else first.name,
                repository.detail(first.choices, first.removed, first.note),
                targets,
            ) { picked = null }
        }
        if (changing) {
            AllergySheet(
                repository,
                table,
                view?.name.orEmpty(),
                view?.sitting,
                review?.allergies.orEmpty(),
            ) { changing = false }
        }
    }
}

private fun lines(lines: List<DraftLineView>): List<Line> = lines
    .groupBy { listOf(it.name, it.price, it.choices, it.removed, it.note, it.menu != null, it.half, it.station) }
    .values
    .toList()

private fun groups(
    repository: LolaRepository,
    review: ReviewView,
    added: List<Course>,
    together: Boolean,
    hold: Boolean,
    onFlip: () -> Unit,
    onRemove: (Course) -> Unit,
): List<Group<Line>> = (listOf(null) + Course.entries).mapNotNull { course ->
    val section = review.sections.firstOrNull { it.course == course }
    if (section == null && course !in added) return@mapNotNull null
    val name = repository.courseName(course)
    val goes = together || course == null || (!hold && section?.goesOut == true)
    Group(
        key(course),
        "section-${key(course)}",
        name,
        lines(section?.lines.orEmpty()),
        empty = repository.text("section-empty"),
    ) {
        if (section == null) {
            val remove = repository.text("section-remove", "section" to name)
            IconButton(onClick = { course?.let(onRemove) }) {
                Icon(Icons.Filled.Close, contentDescription = remove)
            }
        } else {
            Pill(repository.text(if (goes) "section-out" else "section-wait"), if (goes) Amber else Grey)
            // Only what would go out now can be held, and let go again.
            if (!together && course != null && section.goesOut) {
                val flip = repository.text(
                    if (hold) "section-flip-send" else "section-flip-hold",
                    "section" to name,
                )
                IconButton(onClick = onFlip, modifier = Modifier.testTag("flip-${key(course)}")) {
                    Text("\u21C5", Modifier.semantics { contentDescription = flip }, fontSize = 22.sp)
                }
            }
        }
    }
}

@Composable
private fun RowScope.Line(repository: LolaRepository, table: String, review: ReviewView, units: Line) {
    val line = units.first()
    // Menus are numbered as they were written.
    val menus = review.sections.flatMap { it.lines }.mapNotNull { it.menu }.distinct().sorted()
    val persons = units.mapNotNull { it.menu }.map { menus.indexOf(it) + 1 }.sorted()
    Column(
        Modifier
            .weight(1f)
            .testTag("draft-line")
            .semantics(mergeDescendants = true) {}
            .padding(12.dp),
    ) {
        Text(line.name, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
        val menu = if (persons.isEmpty()) {
            null
        } else {
            repository.text("menu-persons", "numbers" to persons.joinToString())
        }
        val half = line.half?.let { repository.text(if (it) "menu-half" else "menu-full") }
        val detail = listOfNotNull(menu, half, repository.detail(line.choices, line.removed, line.note))
            .filter { it.isNotEmpty() }
            .joinToString(" · ")
        if (detail.isNotEmpty()) Text(detail)
        val warnings = listOfNotNull(
            repository.warning(line.clash),
            if (line.soldOut) repository.text("sold-out") else null,
        )
        warnings.forEach { Text(it, fontWeight = FontWeight.Bold) }
    }
    val remove = repository.text("remove-one")
    Choice(
        "\u2212",
        { repository.tap(Action.DraftRemove(table, units.last().unit)) },
        Modifier.semantics { contentDescription = remove },
    )
    Text("${units.size}", Modifier.padding(horizontal = 6.dp), fontSize = 20.sp, fontWeight = FontWeight.Bold)
    if (line.menu == null) {
        val more = repository.text("add-one")
        Choice(
            "+",
            { repository.tap(Action.DraftDuplicate(table, line.unit)) },
            Modifier.semantics { contentDescription = more },
        )
    }
}
