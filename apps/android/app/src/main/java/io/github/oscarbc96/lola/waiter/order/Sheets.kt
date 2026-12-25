package io.github.oscarbc96.lola.waiter.order

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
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
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.ArticleTile
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Component
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.Variation
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaPartIn
import io.github.oscarbc96.lola.theme.LolaThemeTokens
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
        warning = repository.warning(tile.clash),
        allergens = repository.allergenLine(tile.allergens),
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
    allergens: String? = null,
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
            allergens?.takeIf { it != warning }?.let { Text(it) }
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

/** The allergies of the table; before the first order they stay with the draft. */
@Composable
internal fun AllergySheet(
    repository: LolaRepository,
    table: String,
    name: String,
    sitting: String?,
    current: List<Allergen>,
    onClose: () -> Unit,
) {
    var chosen by remember { mutableStateOf(current.toSet()) }
    // What arrives while the sheet is open is not taken away by saving it.
    val seen = remember { current }
    val save = { list: List<Allergen> ->
        repository.tap(
            if (sitting == null) {
                Action.DraftAllergies(table, list, seen)
            } else {
                Action.SetTableAllergies(sitting, list, seen)
            },
        )
        onClose()
    }
    Sheet(
        "allergy-sheet",
        onClose,
        buttons = {
            Choice(repository.text("allergies-none"), { save(emptyList()) }, height = 56)
            Choice(
                repository.text("save"),
                { save(Allergen.entries.filter { it in chosen }) },
                Modifier.weight(1f).testTag("allergy-save"),
                primary = true,
                height = 56,
            )
        },
    ) {
        ScrollingColumn {
            SheetTitle(repository.text("allergies-title", "name" to name))
            Chips {
                Allergen.entries.forEach {
                    Choice(
                        repository.name(it),
                        { chosen = if (it in chosen) chosen - it else chosen + it },
                        Modifier.testTag("allergy-${it.name}"),
                        chosen = it in chosen,
                    )
                }
            }
        }
    }
}
