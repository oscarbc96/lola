package io.github.oscarbc96.lola.admin

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.mergedAllergens
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.theme.categoryColourCount
import io.github.oscarbc96.lola.theme.categoryTint
import io.github.oscarbc96.lola.ui.ConnectionBanner
import kotlinx.coroutines.launch
import java.io.Serializable

/** An article open in the editor: as it was and as it is typed. */
internal data class Editing(
    val original: ArticleDraft,
    val draft: ArticleDraft,
    val isNew: Boolean,
) : Serializable {
    companion object {
        fun new(id: String, category: String) = ArticleDraft(id, category = category).let { Editing(it, it, true) }

        fun of(article: Article, left: Availability?, separator: Char) =
            ArticleDraft.from(article, left, separator).let { Editing(it, it, false) }
    }
}

/** Where an article goes out, as the list of the editor offers it. */
private val DESTINATIONS = listOf(
    Station.BAR to null,
    Station.KITCHEN to Course.STARTERS,
    Station.KITCHEN to Course.MAINS,
    Station.KITCHEN to Course.DESSERTS,
)

private fun destinationId(station: Station, course: Course?): String = when {
    station == Station.BAR -> "article-goes-bar"
    course == Course.STARTERS -> "article-goes-first"
    course == Course.MAINS -> "article-goes-second"
    course == Course.DESSERTS -> "article-goes-third"
    course == Course.FIRST -> "course-first"
    course == Course.EXTRA -> "course-extra"
    else -> "role-kitchen"
}

/** Which grid of allergens is open: of the article, of one of its components or of an option. */
private const val OF_ARTICLE = ""

/** An option has no id: its places stand for it. */
private fun ofOption(variation: Int, option: Int) = "$variation:$option"

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun ArticleEditor(
    repository: LolaRepository,
    connection: ConnectionView,
    writes: AdminWrites,
    editing: Editing,
    onChange: (ArticleDraft) -> Unit,
    onClose: () -> Unit,
    askPin: (() -> Unit) -> Unit,
) {
    val colors = LolaThemeTokens.colors
    val focus = LocalFocusManager.current
    val scope = rememberCoroutineScope()
    val articles by repository.adminArticles.collectAsState()
    val colours by repository.adminCategoryColours.collectAsState()
    var busy by remember { mutableStateOf(false) }
    var problem by rememberSaveable { mutableStateOf<String?>(null) }
    var grid by rememberSaveable { mutableStateOf<String?>(null) }
    var confirm by remember { mutableStateOf<Confirm?>(null) }
    val current by rememberUpdatedState(editing)
    val draft = editing.draft
    val name = draft.name.ifBlank { repository.text("article-new") }

    fun write(actions: () -> List<Action>) {
        if (busy) return
        busy = true
        focus.clearFocus()
        scope.launch {
            when (val written = writes.write(*actions().toTypedArray())) {
                Written.Done -> onClose()
                Written.NeedsPin -> askPin { write(actions) }
                is Written.No -> problem = written.message
            }
            busy = false
        }
    }

    fun save() = write {
        var done = current.draft.withPending(repository::newId)
        if (current.isNew) {
            val last = articles.orEmpty().filter { it.category == done.category }.maxOfOrNull { it.position }
            done = done.copy(position = last?.plus(1u) ?: 0u)
        }
        listOfNotNull(
            Action.UpsertArticle(done.toArticle()),
            leftChange(current.original.units, done.units)?.let { Action.SetSoldOut(done.id, it) },
        )
    }

    // The colour is of the category, for every phone: it does not wait for "save".
    fun paint(number: Int) {
        val action = Action.SetCategoryColour(current.draft.category, number.toUByte())
        scope.launch {
            when (val written = writes.write(action)) {
                Written.Done -> problem = null
                Written.NeedsPin -> askPin { paint(number) }
                is Written.No -> problem = written.message
            }
        }
    }

    fun leave() {
        focus.clearFocus()
        if (editing.draft == editing.original) return onClose()
        confirm = Confirm(
            repository.text("admin-leave-title"),
            if (editing.isNew) {
                repository.text("admin-leave-new")
            } else {
                repository.text("admin-leave-text", "name" to editing.original.name)
            },
            repository.text("admin-leave-yes"),
            danger = true,
            run = onClose,
        )
    }

    BackHandler { leave() }
    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.imePadding(),
            bottomBar = {
                Surface(color = colors.surface) {
                    Pill(
                        repository.text("admin-save"),
                        ::save,
                        Modifier.fillMaxWidth().navigationBarsPadding().padding(16.dp, 12.dp).testTag("article-save"),
                        color = colors.primary,
                        content = colors.onPrimary,
                        enabled = draft.valid && !busy,
                    )
                }
            },
        ) { padding ->
            Column(
                Modifier
                    .fillMaxSize()
                    .padding(padding)
                    .verticalScroll(rememberScrollState())
                    .padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconButton(onClick = ::leave, Modifier.testTag("admin-back")) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, repository.text("back"))
                    }
                    Text(
                        repository.text(if (editing.isNew) "article-new" else "article-edit"),
                        Modifier.semantics { heading() },
                        fontSize = 28.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
                connection.banner?.let { ConnectionBanner(it) }
                problem?.let { ConnectionBanner(it) }
                Field(
                    repository.text("article-name"),
                    draft.name,
                    { onChange(draft.copy(name = it)) },
                    Modifier.testTag("article-name"),
                )
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Field(
                        repository.text("article-price"),
                        draft.price,
                        { onChange(draft.copy(price = it)) },
                        Modifier.weight(1f).testTag("article-price"),
                        keyboard = KeyboardType.Decimal,
                    )
                    Field(
                        repository.text("article-units"),
                        draft.units,
                        { onChange(draft.copy(units = it)) },
                        Modifier.weight(1f).testTag("article-units"),
                        hint = repository.text("article-no-limit"),
                        keyboard = KeyboardType.Number,
                    )
                }
                Field(
                    repository.text("article-family"),
                    draft.category,
                    { onChange(draft.copy(category = it)) },
                    Modifier.testTag("article-family"),
                )
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    articles.orEmpty().map { it.category }.distinct().forEach {
                        Choice(
                            draft.category == it,
                            it,
                            { onChange(draft.copy(category = it)) },
                            Modifier.testTag("family-$it"),
                        )
                    }
                }
                val colour = colours?.get(draft.category)
                if (colour != null) {
                    CategoryColours(repository, draft.category, colour.toInt(), ::paint)
                }
                Destination(repository, draft, onChange)
                Row(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(min = 52.dp)
                        .toggleable(draft.usual, role = Role.Checkbox) { onChange(draft.copy(usual = it)) }
                        .testTag("article-usual"),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Checkbox(draft.usual, onCheckedChange = null)
                    Text(repository.text("article-usual"), fontSize = 18.sp, fontWeight = FontWeight.Bold)
                }
                Components(repository, draft, onChange, onGrid = { grid = it })
                Surface(
                    onClick = {
                        focus.clearFocus()
                        grid = OF_ARTICLE
                    },
                    modifier = Modifier.fillMaxWidth().testTag("article-allergens"),
                    shape = RoundedCornerShape(16.dp),
                    color = colors.surface,
                    contentColor = colors.ink,
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row {
                            Text(
                                repository.text("article-allergens"),
                                Modifier.weight(1f),
                                fontSize = 18.sp,
                                fontWeight = FontWeight.Bold,
                            )
                            Text(repository.text("article-allergens-change"), fontWeight = FontWeight.Bold)
                        }
                        AllergenLines(repository, draft.added)
                        if (!draft.reviewed) {
                            Text(repository.text("article-allergens-unreviewed"), fontWeight = FontWeight.Bold)
                        } else if (mergedAllergens(draft.added.levels(), draft.held).isEmpty()) {
                            Text(repository.text("article-allergens-none"))
                        }
                    }
                }
                Variations(repository, draft, onChange, onGrid = { grid = it })
                if (!editing.isNew) {
                    Pill(
                        repository.text("article-delete"),
                        {
                            focus.clearFocus()
                            confirm = Confirm(
                                repository.text("article-delete-title", "name" to editing.original.name),
                                repository.text("article-delete-text"),
                                repository.text("article-delete-yes"),
                                danger = true,
                                run = { write { listOf(Action.RemoveArticle(draft.id)) } },
                            )
                        },
                        Modifier.fillMaxWidth().testTag("article-delete"),
                        color = Color.Transparent,
                        content = colors.onDangerContainer,
                        enabled = !busy,
                        icon = Icons.Filled.Delete,
                    )
                }
            }
        }
        grid?.let { of ->
            val component = draft.components.find { it.id == of }
            val places = draft.variations.indices.flatMap { v -> draft.variations[v].options.indices.map { v to it } }
            val place = places.find { (v, o) -> ofOption(v, o) == of }
            val option = place?.let { (v, o) -> draft.variations[v].options[o] }
            AllergenSheet(
                repository,
                component?.name ?: option?.name ?: name,
                component?.allergens ?: option?.allergens ?: draft.added,
                if (component == null && option == null) draft.held else emptyList(),
                onClose = { grid = null },
                onDone = { chosen ->
                    grid = null
                    onChange(
                        when {
                            component != null -> draft.copy(
                                components = draft.components.map {
                                    if (it.id == of) it.copy(allergens = chosen) else it
                                },
                            )
                            place != null -> draft.withOptionAllergens(place.first, place.second, chosen)
                            // Keeping the grid of the article is checking its allergens.
                            else -> draft.copy(added = chosen, reviewed = true)
                        },
                    )
                },
            )
        }
        confirm?.let { ConfirmDialog(it, repository.text("admin-cancel")) { confirm = null } }
    }
}

/** The colours a category can have, with the one it has marked. */
@Composable
private fun CategoryColours(repository: LolaRepository, category: String, colour: Int, onPick: (Int) -> Unit) {
    val colors = LolaThemeTokens.colors
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(repository.text("article-colour", "category" to category), fontWeight = FontWeight.Bold)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            repeat(categoryColourCount) { number ->
                val label = repository.text("article-colour-choice", "number" to (number + 1).toString())
                Box(
                    Modifier
                        .size(48.dp)
                        .background(categoryTint(number) ?: colors.surface, CircleShape)
                        .selectable(selected = number == colour, role = Role.RadioButton) { onPick(number) }
                        .semantics { contentDescription = label }
                        .testTag("colour-$number"),
                    contentAlignment = Alignment.Center,
                ) {
                    if (number == colour) Icon(Icons.Filled.Check, contentDescription = null, tint = colors.ink)
                }
            }
        }
    }
}

@Composable
private fun Destination(repository: LolaRepository, draft: ArticleDraft, onChange: (ArticleDraft) -> Unit) {
    var open by remember { mutableStateOf(false) }
    val colors = LolaThemeTokens.colors
    Column {
        Text(repository.text("article-goes-to"), fontWeight = FontWeight.Bold)
        Box {
            Surface(
                onClick = { open = true },
                modifier = Modifier.fillMaxWidth().testTag("article-goes-to"),
                shape = RoundedCornerShape(8.dp),
                color = colors.surface,
                contentColor = colors.ink,
                border = BorderStroke(1.dp, colors.onDisabled),
            ) {
                Row(
                    Modifier.heightIn(min = 52.dp).padding(horizontal = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(repository.text(destinationId(draft.station, draft.course)), Modifier.weight(1f))
                    Icon(Icons.Filled.ArrowDropDown, contentDescription = null)
                }
            }
            DropdownMenu(open, onDismissRequest = { open = false }, containerColor = colors.surface) {
                DESTINATIONS.forEach { (station, course) ->
                    DropdownMenuItem(
                        text = { Text(repository.text(destinationId(station, course))) },
                        onClick = {
                            open = false
                            onChange(draft.copy(station = station, course = course))
                        },
                    )
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Components(
    repository: LolaRepository,
    draft: ArticleDraft,
    onChange: (ArticleDraft) -> Unit,
    onGrid: (String) -> Unit,
) {
    val colors = LolaThemeTokens.colors
    val focus = LocalFocusManager.current
    Card {
        Text(repository.text("article-components"), fontSize = 18.sp, fontWeight = FontWeight.Bold)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            draft.components.forEach { component ->
                Surface(shape = RoundedCornerShape(24.dp), color = colors.chip, contentColor = colors.ink) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Surface(
                            onClick = {
                                focus.clearFocus()
                                onGrid(component.id)
                            },
                            modifier = Modifier.heightIn(min = 48.dp),
                            color = colors.chip,
                            contentColor = colors.ink,
                        ) {
                            Column(Modifier.padding(start = 16.dp, top = 4.dp, bottom = 4.dp)) {
                                Text(component.name, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
                                Text(
                                    allergenWords(repository, component.allergens)
                                        .ifEmpty { repository.text("article-allergens") },
                                    fontSize = 13.sp,
                                )
                            }
                        }
                        IconButton(onClick = { onChange(draft.copy(components = draft.components - component)) }) {
                            Icon(
                                Icons.Filled.Close,
                                repository.text("article-component-remove", "name" to component.name),
                            )
                        }
                    }
                }
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Field(
                repository.text("article-component-new"),
                draft.pending,
                { onChange(draft.copy(pending = it)) },
                Modifier.weight(1f).testTag("article-component"),
                hint = repository.text("article-component-hint"),
            )
            IconButton(
                onClick = { onChange(draft.withPending(repository::newId)) },
                Modifier.testTag("component-add"),
            ) {
                Icon(Icons.Filled.Add, repository.text("article-component-add"))
            }
        }
    }
}

@Composable
private fun Variations(
    repository: LolaRepository,
    draft: ArticleDraft,
    onChange: (ArticleDraft) -> Unit,
    onGrid: (String) -> Unit,
) {
    val focus = LocalFocusManager.current
    Text(repository.text("article-variations"), fontSize = 20.sp, fontWeight = FontWeight.Bold)
    draft.variations.forEachIndexed { at, group ->
        fun put(changed: VariationDraft) =
            onChange(draft.copy(variations = draft.variations.mapIndexed { i, old -> if (i == at) changed else old }))
        Card {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Field(
                    repository.text("article-variation-name"),
                    group.name,
                    { put(group.copy(name = it)) },
                    Modifier.weight(1f).testTag("variation-name"),
                    hint = repository.text("article-variation-hint"),
                )
                IconButton(onClick = { onChange(draft.copy(variations = draft.variations - group)) }) {
                    Icon(Icons.Filled.Delete, repository.text("article-variation-remove", "name" to group.name))
                }
            }
            group.options.forEachIndexed { o, option ->
                fun change(changed: OptionDraft) =
                    put(group.copy(options = group.options.mapIndexed { i, old -> if (i == o) changed else old }))
                val number = (o + 1).toString()
                val supplement = repository.text("article-option-supplement", "number" to number)
                Row(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Field(
                        repository.text("article-option", "number" to number),
                        option.name,
                        { change(option.copy(name = it)) },
                        Modifier.weight(2f).testTag("option-name-$number"),
                    )
                    Field(
                        "+ €",
                        option.supplement,
                        { change(option.copy(supplement = it)) },
                        Modifier.weight(1f).semantics { contentDescription = supplement },
                        keyboard = KeyboardType.Decimal,
                    )
                    IconButton(onClick = { put(group.copy(options = group.options.filterIndexed { i, _ -> i != o })) }) {
                        Icon(Icons.Filled.Close, repository.text("article-option-remove", "number" to number))
                    }
                }
                // An option with no name is not kept.
                if (option.name.isNotBlank()) {
                    val label = repository.text("article-allergens")
                    val words = allergenWords(repository, option.allergens)
                    Pill(
                        if (words.isEmpty()) label else "$label: $words",
                        {
                            focus.clearFocus()
                            onGrid(ofOption(at, o))
                        },
                        Modifier.fillMaxWidth().testTag("option-allergens-$number"),
                    )
                }
            }
            Pill(
                repository.text("article-option-add"),
                { onChange(draft.withOption(at)) },
                Modifier.fillMaxWidth(),
                icon = Icons.Filled.Add,
            )
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(group.required, { put(group.copy(required = it)) })
                Text(repository.text("article-variation-required"), fontWeight = FontWeight.SemiBold)
            }
        }
    }
    Pill(
        repository.text("article-variation-add"),
        { onChange(draft.withVariation()) },
        Modifier.fillMaxWidth().testTag("variation-add"),
        icon = Icons.Filled.Add,
    )
}
