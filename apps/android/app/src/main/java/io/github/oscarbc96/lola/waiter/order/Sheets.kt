package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.ArticleTile
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Component
import io.github.oscarbc96.lola.core.ShownAllergies
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.Variation
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.AllergenIcon
import io.github.oscarbc96.lola.ui.allergensInOrder
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Sheet
import io.github.oscarbc96.lola.waiter.allergenLine
import io.github.oscarbc96.lola.waiter.name
import io.github.oscarbc96.lola.waiter.warning

@Composable
private fun SheetTitle(text: String) {
    Text(text, fontSize = 22.sp, fontWeight = FontWeight.Bold)
}

/** Buttons side by side, going to the next line when there is no room. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun Chips(content: @Composable () -> Unit) {
    FlowRow(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) { content() }
}

@Composable
private fun ScrollingColumn(content: @Composable () -> Unit) {
    Column(
        Modifier.verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) { content() }
}

/** The options of an article taken on its own, with the way to mark it sold out. */
@Composable
internal fun ArticleOptions(
    repository: LolaRepository,
    table: String,
    tile: ArticleTile,
    onClose: () -> Unit,
) {
    val soldOut = tile.availability is Availability.SoldOut
    OptionsSheet(
        repository,
        title = "${tile.name} · ${repository.money(tile.price)}",
        price = tile.price,
        warning = repository.warning(tile.clash),
        allergens = repository.allergenLine(tile.allergens),
        marks = tile.allergens.orEmpty().map { it.allergen },
        variations = tile.variations,
        components = tile.components,
        withNote = true,
        soldOut = soldOut,
        onSoldOut = {
            val next = if (soldOut) Availability.Available else Availability.SoldOut
            repository.tap(Action.SetSoldOut(tile.id, next))
            onClose()
        },
        onClose = onClose,
    ) { choices, removed, note ->
        repository.tap(Action.DraftAdd(table, tile.id, choices, removed, note))
        onClose()
    }
}

/** Variations to choose, components to take out and a note. */
@Composable
internal fun OptionsSheet(
    repository: LolaRepository,
    title: String,
    price: Long,
    warning: String?,
    allergens: String? = null,
    marks: List<Allergen> = emptyList(),
    variations: List<Variation>,
    components: List<Component>,
    withNote: Boolean,
    soldOut: Boolean,
    onSoldOut: (() -> Unit)?,
    onClose: () -> Unit,
    onAdd: (choices: List<String>, removed: List<String>, note: String) -> Unit,
) {
    var chosen by remember { mutableStateOf(emptyMap<Int, String>()) }
    var removed by remember { mutableStateOf(emptySet<String>()) }
    var note by remember { mutableStateOf("") }
    val missing = variations.filterIndexed { index, it -> it.required && index !in chosen }
    val supplement = variations.withIndex().sumOf { (index, variation) ->
        variation.options.find { it.name == chosen[index] }?.supplement ?: 0L
    }
    Sheet(
        "options",
        onClose,
        buttons = {
            Choice(repository.text("close"), onClose, Modifier.testTag("sheet-close"), height = 56)
            Choice(
                if (missing.isEmpty()) {
                    repository.text("add-priced", "price" to repository.money(price + supplement))
                } else {
                    repository.text("missing-choice", "name" to missing.first().name)
                },
                {
                    onAdd(
                        variations.indices.mapNotNull { chosen[it] },
                        components.map { it.id }.filter { it in removed },
                        note.trim(),
                    )
                },
                Modifier.weight(1f).testTag("sheet-add"),
                enabled = missing.isEmpty() && !soldOut,
                primary = true,
                height = 56,
            )
        },
    ) {
        ScrollingColumn {
            SheetTitle(title)
            warning?.let { Text(it, fontWeight = FontWeight.Bold) }
            allergens?.takeIf { it != warning }?.let { Text(it) }
            if (marks.isNotEmpty()) Chips { marks.forEach { AllergenIcon(it, 28.dp) } }
            variations.forEachIndexed { index, variation ->
                val heading = if (variation.required) {
                    "${variation.name} · ${repository.text("required")}"
                } else {
                    variation.name
                }
                Text(heading, fontWeight = FontWeight.SemiBold)
                Chips {
                    variation.options.forEach { option ->
                        val extra = option.supplement.takeIf { it != 0L }
                            ?.let { " +${repository.money(it)}" }
                            .orEmpty()
                        Choice(
                            option.name + extra,
                            {
                                chosen = if (chosen[index] == option.name) {
                                    chosen - index
                                } else {
                                    chosen + (index to option.name)
                                }
                            },
                            Modifier.testTag("option-${option.name}"),
                            chosen = chosen[index] == option.name,
                        )
                    }
                }
            }
            if (components.isNotEmpty()) {
                Text(repository.text("remove-hint"), fontWeight = FontWeight.SemiBold)
                Chips {
                    components.forEach { part ->
                        val gone = part.id in removed
                        Choice(
                            if (gone) repository.text("without", "name" to part.name) else part.name,
                            { removed = if (gone) removed - part.id else removed + part.id },
                            Modifier.testTag("component-${part.name}"),
                            chosen = gone,
                        )
                    }
                }
            }
            if (withNote) {
                OutlinedTextField(
                    note,
                    { note = it },
                    Modifier.fillMaxWidth(),
                    label = { Text(repository.text("note-hint")) },
                )
            }
            if (onSoldOut != null) {
                Choice(
                    repository.text(if (soldOut) "available-again" else "sold-out"),
                    onSoldOut,
                    Modifier.testTag("sold-out"),
                )
            }
        }
    }
}

/** What is not on the menu, in the words of the table. The price can wait. */
@Composable
internal fun SpecialSheet(repository: LolaRepository, table: String, onClose: () -> Unit) {
    var text by remember { mutableStateOf("") }
    var price by remember { mutableStateOf("") }
    var station by remember { mutableStateOf(Station.KITCHEN) }
    val cents = if (price.isBlank()) null else repository.parseMoney(price)
    val badPrice = price.isNotBlank() && cents == null
    Sheet(
        "special-sheet",
        onClose,
        buttons = {
            Choice(repository.text("close"), onClose, height = 56)
            Choice(
                repository.text("add"),
                {
                    repository.tap(Action.DraftAddSpecial(table, text.trim(), station, cents, null))
                    onClose()
                },
                Modifier.weight(1f).testTag("special-add"),
                enabled = text.isNotBlank() && !badPrice,
                primary = true,
                height = 56,
            )
        },
    ) {
        ScrollingColumn {
            SheetTitle(repository.text("special"))
            OutlinedTextField(
                text,
                { text = it },
                Modifier.fillMaxWidth().testTag("special-text"),
                label = { Text(repository.text("special-what")) },
            )
            OutlinedTextField(
                price,
                { price = it },
                Modifier.fillMaxWidth().testTag("special-price"),
                label = { Text(repository.text("special-price")) },
                isError = badPrice,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                singleLine = true,
            )
            if (badPrice) Text(repository.text("special-bad-price"))
            Chips {
                Station.entries.forEach {
                    Choice(
                        repository.text(if (it == Station.BAR) "station-bar" else "station-kitchen"),
                        { station = it },
                        chosen = station == it,
                    )
                }
            }
        }
    }
}

/** How many allergens go side by side. */
private const val ACROSS = 4

/**
 * The allergies of the table and who has them; before the first order they stay
 * with the draft.
 */
@Composable
internal fun AllergySheet(
    repository: LolaRepository,
    table: String,
    name: String,
    sitting: String?,
    current: ShownAllergies?,
    onClose: () -> Unit,
) {
    // What arrives while the sheet is open is not taken away by saving it.
    val seen = remember { current ?: ShownAllergies(emptyList(), "") }
    var chosen by remember { mutableStateOf(seen.allergies.map { it.allergen }.toSet()) }
    var note by remember { mutableStateOf(seen.note) }
    val save = {
        val list = Allergen.entries.filter { it in chosen }
        repository.tap(
            if (sitting == null) {
                Action.DraftAllergies(table, list, note.trim(), seen)
            } else {
                Action.SetTableAllergies(sitting, list, note.trim(), seen)
            },
        )
        onClose()
    }
    Sheet(
        "allergy-sheet",
        onClose,
        buttons = {
            Choice(
                repository.text(if (chosen.isEmpty() && note.isBlank()) "allergies-none" else "save"),
                save,
                Modifier.weight(1f).testTag("allergy-save"),
                primary = true,
                height = 64,
            )
        },
    ) {
        ScrollingColumn {
            Text(
                repository.text("allergies-title", "name" to name),
                fontSize = 26.sp,
                fontWeight = FontWeight.Bold,
            )
            allergensInOrder.chunked(ACROSS).forEach { row ->
                Row(
                    Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    row.forEach {
                        AllergenCell(
                            it,
                            repository.name(it),
                            chosen = it in chosen,
                            onClick = { chosen = if (it in chosen) chosen - it else chosen + it },
                            Modifier.weight(1f).fillMaxHeight().testTag("allergy-${it.name}"),
                        )
                    }
                    repeat(ACROSS - row.size) { Spacer(Modifier.weight(1f)) }
                }
            }
            Text(repository.text("allergies-note"), fontWeight = FontWeight.SemiBold)
            OutlinedTextField(
                note,
                { note = it },
                Modifier.fillMaxWidth().testTag("allergy-note"),
                placeholder = { Text(repository.text("allergies-note-hint")) },
            )
        }
    }
}

/** An allergen to choose. A chosen one has a tick and an edge, not only another colour. */
@Composable
private fun AllergenCell(
    allergen: Allergen,
    name: String,
    chosen: Boolean,
    onClick: () -> Unit,
    modifier: Modifier,
) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        modifier = modifier.heightIn(min = 88.dp).semantics { selected = chosen },
        shape = RoundedCornerShape(14.dp),
        color = if (chosen) colors.dangerContainer else colors.surface,
        contentColor = colors.ink,
        border = if (chosen) BorderStroke(3.dp, colors.onDangerContainer) else null,
    ) {
        Box {
            Column(
                Modifier.fillMaxWidth().align(Alignment.Center).padding(horizontal = 3.dp, vertical = 8.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                AllergenIcon(allergen, 42.dp)
                Text(
                    name,
                    fontSize = 14.sp,
                    lineHeight = 16.sp,
                    fontWeight = FontWeight.Bold,
                    textAlign = TextAlign.Center,
                )
            }
            if (chosen) {
                Icon(
                    Icons.Filled.Check,
                    contentDescription = null,
                    Modifier.align(Alignment.TopEnd).padding(4.dp).size(18.dp),
                    tint = colors.onDangerContainer,
                )
            }
        }
    }
}
