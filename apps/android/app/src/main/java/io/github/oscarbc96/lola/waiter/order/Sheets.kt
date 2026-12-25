package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.ArticleTile
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Clash
import io.github.oscarbc96.lola.core.Component
import io.github.oscarbc96.lola.core.ShownAllergies
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.Variation
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaPartIn
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.AllergenIcon
import io.github.oscarbc96.lola.ui.allergensInOrder
import io.github.oscarbc96.lola.ui.columns
import io.github.oscarbc96.lola.waiter.AllergenList
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Sheet
import io.github.oscarbc96.lola.waiter.name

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

/** The clash with an allergy of the table, impossible to miss. */
@Composable
private fun Alert(text: String) {
    Surface(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = LolaLight.onDangerContainer,
        contentColor = Color.White,
    ) {
        Text(
            text,
            Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
            fontSize = 17.sp,
            fontWeight = FontWeight.Bold,
        )
    }
}

/**
 * A part of the dish: green while it goes in; pink and struck through once taken
 * out, so that it never looks like an added extra.
 */
@Composable
private fun PartChip(name: String, removedAs: String?, modifier: Modifier, onClick: () -> Unit) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        modifier = modifier.heightIn(min = LolaMinTouchTarget).semantics {
            selected = removedAs != null
            if (removedAs != null) stateDescription = removedAs
        },
        shape = RoundedCornerShape(10.dp),
        color = if (removedAs != null) colors.dangerContainer else LolaPartIn,
        contentColor = if (removedAs != null) colors.onDangerContainer else LolaLight.ink,
    ) {
        Box(Modifier.padding(horizontal = 16.dp), contentAlignment = Alignment.Center) {
            Text(
                name,
                fontSize = 17.sp,
                fontWeight = FontWeight.SemiBold,
                textDecoration = if (removedAs != null) TextDecoration.LineThrough else null,
            )
        }
    }
}

/** A field with its name above it. */
@Composable
private fun Field(label: String, field: @Composable () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(label, fontWeight = FontWeight.Bold)
        field()
    }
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
        warning = tile.clashLabel,
        // The warning already says that nobody checked it.
        allergens = { if (tile.clash != Clash.UNKNOWN) AllergenList(repository, tile.allergens, tile.optionAllergens) },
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

/** Marks an article as gone for everyone, or back: at the top, away from adding. */
@Composable
private fun SoldOutPill(repository: LolaRepository, soldOut: Boolean, onClick: () -> Unit) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        modifier = Modifier.heightIn(min = LolaMinTouchTarget).testTag("sold-out"),
        shape = RoundedCornerShape(24.dp),
        color = colors.dangerContainer,
        contentColor = colors.onDangerContainer,
    ) {
        Box(Modifier.padding(horizontal = 14.dp), contentAlignment = Alignment.Center) {
            Text(
                repository.text(if (soldOut) "available-again" else "sold-out"),
                fontSize = 16.sp,
                fontWeight = FontWeight.SemiBold,
            )
        }
    }
}

/** Variations to choose, components to take out and a note. */
@Composable
internal fun OptionsSheet(
    repository: LolaRepository,
    title: String,
    price: Long,
    warning: String?,
    allergens: @Composable () -> Unit = {},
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
        color = LolaThemeTokens.colors.surface,
        buttons = {
            Choice(repository.text("close"), onClose, Modifier.testTag("sheet-close"), height = 64)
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
                height = 64,
            )
        },
    ) {
        ScrollingColumn {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Box(Modifier.weight(1f)) { SheetTitle(title) }
                if (onSoldOut != null) SoldOutPill(repository, soldOut, onSoldOut)
            }
            warning?.let { Alert(it) }
            allergens()
            variations.forEachIndexed { index, variation ->
                // A missing choice is named on the button that adds.
                Text(variation.name, fontWeight = FontWeight.SemiBold)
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
                            marks = option.allergens.map { it.allergen },
                        )
                    }
                }
            }
            if (components.isNotEmpty()) {
                Text(repository.text("remove-hint"), fontWeight = FontWeight.SemiBold)
                Chips {
                    components.forEach { part ->
                        val gone = part.id in removed
                        PartChip(
                            part.name,
                            removedAs = if (gone) repository.text("without", "name" to part.name) else null,
                            Modifier.testTag("component-${part.name}"),
                        ) { removed = if (gone) removed - part.id else removed + part.id }
                    }
                }
            }
            if (withNote) {
                Field(repository.text("note-label")) {
                    OutlinedTextField(
                        note,
                        { note = it },
                        Modifier.fillMaxWidth(),
                        placeholder = { Text(repository.text("note-example")) },
                    )
                }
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
        color = LolaThemeTokens.colors.surface,
        buttons = {
            Choice(repository.text("close"), onClose, height = 64)
            Choice(
                repository.text("add"),
                {
                    repository.tap(Action.DraftAddSpecial(table, text.trim(), station, cents, null))
                    onClose()
                },
                Modifier.weight(1f).testTag("special-add"),
                enabled = text.isNotBlank() && !badPrice,
                primary = true,
                height = 64,
            )
        },
    ) {
        ScrollingColumn {
            SheetTitle(repository.text("special"))
            Field(repository.text("special-what")) {
                OutlinedTextField(
                    text,
                    { text = it },
                    Modifier.fillMaxWidth().testTag("special-text"),
                    placeholder = { Text(repository.text("special-example")) },
                )
            }
            Field(repository.text("special-price")) {
                OutlinedTextField(
                    price,
                    { price = it },
                    Modifier.fillMaxWidth().testTag("special-price"),
                    placeholder = { Text(repository.text("special-price-example")) },
                    isError = badPrice,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                    singleLine = true,
                )
            }
            if (badPrice) Text(repository.text("special-bad-price"))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Station.entries.forEach {
                    Choice(
                        repository.text(if (it == Station.BAR) "goes-bar" else "goes-kitchen"),
                        { station = it },
                        Modifier.weight(1f),
                        chosen = station == it,
                        height = 56,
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
            val across = columns(ACROSS)
            allergensInOrder.chunked(across).forEach { row ->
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
                    repeat(across - row.size) { Spacer(Modifier.weight(1f)) }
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
