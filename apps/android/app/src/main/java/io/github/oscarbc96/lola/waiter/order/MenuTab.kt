package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.DailyMenuTile
import io.github.oscarbc96.lola.core.DraftLineView
import io.github.oscarbc96.lola.core.MenuCourse
import io.github.oscarbc96.lola.core.MenuDishTile
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Sheet
import io.github.oscarbc96.lola.waiter.warning

/** The daily menu, one person at a time. */
@Composable
internal fun MenuTab(
    repository: LolaRepository,
    table: String,
    menus: List<DailyMenuTile>,
    lines: List<DraftLineView>,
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

    Column(
        Modifier.fillMaxWidth().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        if (menus.size > 1) {
            Chips {
                menus.forEach { Choice(it.name, { menuId = it.id }, chosen = it.id == menu.id) }
            }
        }
        Chips {
            repeat(maxOf(people.size, diner + 1)) { index ->
                Choice(
                    repository.text("menu-diner", "number" to "${index + 1}"),
                    { diner = index },
                    chosen = index == diner,
                )
            }
            Choice(
                "+ " + repository.text("menu-diner-add"),
                { diner = people.size },
                Modifier.testTag("diner-add"),
            )
        }
        if (own.isEmpty() && diner > 0 && people.size >= diner) {
            Choice(
                repository.text("menu-same", "number" to "$diner"),
                { repository.tap(Action.DraftCopyPerson(table, people[diner - 1].first().menu!!)) },
                Modifier.fillMaxWidth().testTag("menu-same"),
            )
        }
        val half = own.firstOrNull()?.half
        val kind = when (half) {
            null -> repository.text("menu-choose")
            true -> repository.text("menu-half")
            false -> repository.text("menu-full")
        }
        Text(
            "$kind · ${repository.money(own.sumOf { it.price ?: 0L })}",
            Modifier.testTag("menu-sum").semantics(mergeDescendants = true) {},
            fontSize = 20.sp,
            fontWeight = FontWeight.Bold,
        )
        MenuCourse.entries.forEach { course ->
            val dishes = menu.dishes.filter { it.course == course }
            if (dishes.isEmpty()) return@forEach
            Text(repository.text(courseKey(course)), fontSize = 18.sp, fontWeight = FontWeight.Bold)
            dishes.forEach { dish ->
                val there = own.any { it.article == dish.article }
                val soldOut = dish.availability is Availability.SoldOut
                val extra = listOfNotNull(
                    dish.supplement.takeIf { it != 0L }?.let { "+${repository.money(it)}" },
                    if (soldOut) repository.text("sold-out") else null,
                    repository.warning(dish.clash),
                ).joinToString(" · ")
                Choice(
                    if (extra.isEmpty()) dish.name else "${dish.name} · $extra",
                    {
                        if (!there && dish.variations.any { it.required }) {
                            options = dish
                        } else {
                            add(dish, emptyList(), emptyList())
                        }
                    },
                    Modifier.fillMaxWidth().testTag("dish-${dish.name}"),
                    chosen = there,
                    enabled = there || !soldOut,
                    marks = dish.clashAllergens,
                )
            }
        }
        Row(Modifier.padding(vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Choice(
                repository.text("notes"),
                { notes = true },
                Modifier.weight(1f).testTag("menu-notes"),
                enabled = people.isNotEmpty(),
            )
            Choice(
                repository.text("next"),
                { diner += 1 },
                Modifier.weight(1f),
                enabled = own.isNotEmpty(),
            )
        }
    }
    if (notes) NotesDialog(repository, table, people) { notes = false }
    options?.let { dish ->
        FullScreen({ options = null }) {
            OptionsSheet(
                repository,
                title = dish.name,
                price = dish.supplement,
                warning = repository.warning(dish.clash),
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
