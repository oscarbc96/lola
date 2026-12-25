package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.DailyMenuTile
import io.github.oscarbc96.lola.core.DraftLineView
import io.github.oscarbc96.lola.core.MenuCourse
import io.github.oscarbc96.lola.core.MenuDishTile
import io.github.oscarbc96.lola.theme.LolaDone
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.AllergenIcon
import io.github.oscarbc96.lola.ui.columns
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Sheet

/** The daily menu, one person at a time. */
@Composable
internal fun MenuTab(
    repository: LolaRepository,
    table: String,
    menus: List<DailyMenuTile>,
    lines: List<DraftLineView>,
    modifier: Modifier = Modifier,
) {
    var menuId by rememberSaveable { mutableStateOf<String?>(null) }
    var diner by rememberSaveable { mutableIntStateOf(0) }
    var notes by remember { mutableStateOf(false) }
    var options by remember { mutableStateOf<MenuDishTile?>(null) }
    val menu = menus.find { it.id == menuId } ?: menus.firstOrNull() ?: return
    val people = lines.filter { it.menu != null }.groupBy { it.menu!! }.values.toList()
    val own = people.getOrNull(diner).orEmpty()
    val add = { dish: MenuDishTile, choices: List<String>, removed: List<String> ->
        repository.menuDish(
            table,
            diner,
            Action.DraftAddMenuDish(table, menu.id, null, dish.article, choices, removed),
        )
    }

    Column(modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (menus.size > 1) {
            Chips {
                menus.forEach { Choice(it.name, { menuId = it.id }, chosen = it.id == menu.id) }
            }
        }
        Row(
            Modifier.horizontalScroll(rememberScrollState()),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val colors = LolaThemeTokens.colors
            Text(repository.text("menu-tab"), fontWeight = FontWeight.SemiBold)
            repeat(maxOf(people.size, diner + 1)) { index ->
                val on = index == diner
                Person(
                    "${index + 1}",
                    repository.text("menu-diner", "number" to "${index + 1}"),
                    background = when {
                        on -> colors.primary
                        index < people.size -> LolaDone
                        else -> colors.surface
                    },
                    content = when {
                        on -> colors.onPrimary
                        index < people.size -> LolaLight.ink
                        else -> colors.ink
                    },
                    modifier = Modifier.testTag("diner-${index + 1}").semantics { selected = on },
                ) { diner = index }
            }
            Person(
                "+",
                repository.text("menu-diner-add"),
                background = colors.chip,
                content = colors.ink,
                modifier = Modifier.testTag("diner-add"),
            ) { diner = people.size }
        }
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            val across = columns(2)
            MenuCourse.entries.forEach { course ->
                val dishes = menu.dishes.filter { it.course == course }
                if (dishes.isEmpty()) return@forEach
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(repository.text(courseKey(course)), fontSize = 16.sp, fontWeight = FontWeight.Bold)
                    dishes.chunked(across).forEach { row ->
                        Row(
                            Modifier.height(IntrinsicSize.Min),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            row.forEach { dish ->
                                val there = own.any { it.article == dish.article }
                                val soldOut = dish.availability is Availability.SoldOut
                                val supplement = dish.supplement.takeIf { it != 0L }
                                    ?.let { " +${repository.money(it)}" }.orEmpty()
                                val extra = listOfNotNull(
                                    if (soldOut) repository.text("sold-out") else null,
                                    dish.clashLabel,
                                ).joinToString(" · ")
                                val noted = own.any { it.article == dish.article && it.note.isNotEmpty() }
                                val label = dish.name + supplement +
                                    if (noted) " ${repository.text("menu-noted")}" else ""
                                Dish(
                                    if (extra.isEmpty()) label else "$label · $extra",
                                    chosen = there,
                                    enabled = there || !soldOut,
                                    clashes = dish.clashLabel != null,
                                    marks = dish.clashAllergens,
                                    modifier = Modifier.weight(1f).fillMaxHeight().testTag("dish-${dish.name}"),
                                ) {
                                    if (!there && dish.variations.any { it.required }) {
                                        options = dish
                                    } else {
                                        add(dish, emptyList(), emptyList())
                                    }
                                }
                            }
                            if (row.size < across) Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }
            Spacer(Modifier.height(4.dp))
        }
        // Always in sight, however long the menu is.
        Row(
            Modifier.fillMaxWidth().padding(bottom = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val colors = LolaThemeTokens.colors
            val kind = when (own.firstOrNull()?.half) {
                null -> repository.text("menu-choose")
                true -> repository.text("menu-half")
                false -> repository.text("menu-full")
            }
            // The sum wraps before the price, never inside it. No dishes, no sum.
            val sum = repository.money(own.sumOf { it.price ?: 0L }).replace(' ', '\u00A0')
            Text(
                if (own.isEmpty()) kind else "$kind · $sum",
                Modifier.weight(1f).testTag("menu-sum").semantics(mergeDescendants = true) {},
                fontWeight = FontWeight.SemiBold,
            )
            if (own.isEmpty() && diner > 0 && people.size >= diner) {
                Pill(
                    repository.text("menu-same", "number" to "$diner"),
                    colors.ink,
                    colors.ground,
                    Modifier.testTag("menu-same"),
                ) { repository.tap(Action.DraftCopyPerson(table, people[diner - 1].first().menu!!)) }
            }
            if (people.isNotEmpty()) {
                Pill(repository.text("notes"), colors.chip, colors.ink, Modifier.testTag("menu-notes")) {
                    notes = true
                }
            }
            if (own.isNotEmpty() && diner < people.lastIndex) {
                Pill(repository.text("next"), colors.ink, colors.ground, Modifier.testTag("menu-next")) {
                    diner += 1
                }
            }
        }
    }
    if (notes) NotesDialog(repository, table, people) { notes = false }
    options?.let { dish ->
        FullScreen({ options = null }) {
            OptionsSheet(
                repository,
                title = dish.name,
                price = dish.supplement,
                warning = dish.clashLabel,
                variations = dish.variations,
                components = dish.components,
                withNote = false,
                soldOut = false,
                onSoldOut = null,
                onClose = { options = null },
            ) { choices, removed, _ ->
                add(dish, choices, removed)
                options = null
            }
        }
    }
}

@Composable
private fun Person(
    text: String,
    label: String,
    background: Color,
    content: Color,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        modifier = modifier.size(LolaMinTouchTarget).semantics { contentDescription = label },
        shape = CircleShape,
        color = background,
        contentColor = content,
    ) {
        Box(contentAlignment = Alignment.Center) {
            Text(text, fontSize = 20.sp, fontWeight = FontWeight.Bold)
        }
    }
}

/** A dish of the menu; a chosen one is filled. */
@Composable
private fun Dish(
    text: String,
    chosen: Boolean,
    enabled: Boolean,
    clashes: Boolean,
    marks: List<Allergen>,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    val colors = LolaThemeTokens.colors
    val (background, content) = when {
        chosen -> colors.primary to colors.onPrimary
        !enabled -> colors.disabled to colors.onDisabled
        else -> colors.surface to colors.ink
    }
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = LolaMinTouchTarget).semantics { selected = chosen },
        shape = RoundedCornerShape(10.dp),
        color = background,
        contentColor = content,
        border = if (clashes) BorderStroke(3.dp, LolaLight.onDangerContainer) else null,
    ) {
        Row(
            Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            marks.forEach { AllergenIcon(it, 24.dp) }
            Text(text, fontSize = 17.sp, lineHeight = 19.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

@Composable
private fun Pill(
    text: String,
    background: Color,
    content: Color,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    Surface(
        onClick = onClick,
        modifier = modifier.heightIn(min = LolaMinTouchTarget),
        shape = RoundedCornerShape(24.dp),
        color = background,
        contentColor = content,
    ) {
        Box(Modifier.padding(horizontal = 14.dp), contentAlignment = Alignment.Center) {
            Text(text, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

private fun courseKey(course: MenuCourse): String = when (course) {
    MenuCourse.STARTER -> "menu-starter"
    MenuCourse.MAIN -> "menu-main"
    MenuCourse.DESSERT -> "menu-dessert"
    MenuCourse.DRINK -> "menu-drink"
}

/** The menu sits inside the order screen: what covers it needs its own window. */
@Composable
private fun FullScreen(onClose: () -> Unit, content: @Composable () -> Unit) {
    Dialog(
        onDismissRequest = onClose,
        properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
        content = content,
    )
}

/** A note for each dish of each person. */
@Composable
private fun NotesDialog(
    repository: LolaRepository,
    table: String,
    people: List<List<DraftLineView>>,
    onClose: () -> Unit,
) {
    var typed by remember { mutableStateOf(emptyMap<String, String>()) }
    val done = {
        typed.forEach { (unit, note) -> repository.tap(Action.DraftSetNote(table, unit, note.trim())) }
        onClose()
    }
    FullScreen(done) {
        Sheet(
            "notes-sheet",
            done,
            buttons = {
                Choice(
                    repository.text("done"),
                    done,
                    Modifier.weight(1f).testTag("notes-done"),
                    primary = true,
                    height = 56,
                )
            },
        ) {
            Column(
                Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                people.forEachIndexed { index, dishes ->
                    Text(
                        repository.text("menu-diner", "number" to "${index + 1}"),
                        fontWeight = FontWeight.Bold,
                    )
                    dishes.forEach { line ->
                        OutlinedTextField(
                            typed[line.unit] ?: line.note,
                            { typed = typed + (line.unit to it) },
                            Modifier.fillMaxWidth().testTag("note-${line.name}"),
                            label = { Text(line.name) },
                        )
                    }
                }
            }
        }
    }
}
