package io.github.oscarbc96.lola.admin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.MenuCourse
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner

private val MenuCourse.textId
    get() = "admin-menu-${name.lowercase()}"

/** The daily menu. What is typed stays here until it is made the one of today. */
@Composable
internal fun MenuSection(
    repository: LolaRepository,
    saver: Saver,
    host: AdminHost,
) {
    val colors = LolaThemeTokens.colors
    val menus by repository.adminMenus.collectAsState()
    val replaced by repository.adminReplacedMenus.collectAsState()
    val articles by repository.adminArticles.collectAsState()
    val held by repository.adminAllergens.collectAsState()
    var typed by rememberSaveable { mutableStateOf<MenuDraft?>(null) }
    val newId = rememberSaveable { repository.newId() }
    val all = articles ?: return
    val allergens = held ?: return
    val stored = (menus ?: return).firstOrNull()
    val base = stored?.let { MenuDraft.from(it, decimal) } ?: MenuDraft(newId)
    val draft = typed ?: base
    val dirty = draft != base
    val active = stored != null && !dirty
    val leave = repository.text("admin-leave-text", "name" to repository.text("admin-menu-title"))
    SideEffect { host.unsaved(leave.takeIf { dirty }) }
    // The last one saved: the stored one while this screen differs from it, else
    // the one the stored one replaced.
    val last = stored?.let { if (dirty) it else replaced.orEmpty().find { old -> old.id == it.id } }
    val lastDishes = last?.let { MenuDraft.from(it, decimal).dishes }
        .orEmpty()
        .filter { dish -> all.any { it.id == dish.article } }

    Column(Modifier.fillMaxSize().imePadding()) {
        Column(
            Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            saver.problem?.let { ConnectionBanner(it) }
            val copyTitle = repository.text("admin-menu-copy-title")
            val copyText = repository.text("admin-menu-copy-text")
            val copyYes = repository.text("admin-menu-copy-yes")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Field(
                    repository.text("admin-menu-full"),
                    draft.full,
                    { typed = draft.copy(full = it) },
                    Modifier.weight(1f).testTag("menu-full"),
                    keyboard = KeyboardType.Decimal,
                )
                Field(
                    repository.text("admin-menu-half"),
                    draft.half,
                    { typed = draft.copy(half = it) },
                    Modifier.weight(1f).testTag("menu-half"),
                    keyboard = KeyboardType.Decimal,
                )
                Field(
                    repository.text("admin-menu-extra-dish"),
                    draft.extra,
                    { typed = draft.copy(extra = it) },
                    Modifier.weight(1f).testTag("menu-extra"),
                    keyboard = KeyboardType.Decimal,
                )
            }
            Pill(
                repository.text("admin-menu-copy"),
                {
                    host.confirm(
                        Confirm(copyTitle, copyText, copyYes, danger = false) {
                            typed = draft.copy(dishes = lastDishes)
                        },
                    )
                },
                Modifier.fillMaxWidth().testTag("menu-copy"),
                enabled = lastDishes.isNotEmpty(),
                icon = Icons.AutoMirrored.Filled.List,
            )
            MenuCourse.entries.forEach { course ->
                Card {
                    Text(repository.text(course.textId), fontSize = 20.sp, fontWeight = FontWeight.Bold)
                    draft.dishes.filter { it.course == course }.forEach { dish ->
                        val article = all.find { it.id == dish.article }
                        Dish(repository, article, allergens[dish.article], dish, saver, host) { changed ->
                            typed = draft.copy(
                                dishes = draft.dishes.mapNotNull { if (it === dish) changed else it },
                            )
                        }
                    }
                    AddDish(
                        repository,
                        course,
                        all.filter { article -> draft.dishes.none { it.course == course && it.article == article.id } },
                    ) { typed = draft.copy(dishes = draft.dishes + DishDraft(it.id, course)) }
                }
            }
        }
        val title = repository.text("admin-menu-activate-title")
        val text = repository.text("admin-menu-activate-text")
        val yes = repository.text("admin-menu-activate")
        val name = repository.text("admin-menu-title")
        Pill(
            repository.text(if (active) "admin-menu-active" else "admin-menu-activate"),
            {
                host.confirm(
                    Confirm(title, text, yes, danger = false) {
                        saver.write(listOf(Action.UpsertDailyMenu(draft.toMenu(name)))) { typed = null }
                    },
                )
            },
            Modifier.fillMaxWidth().padding(16.dp, 8.dp).testTag("menu-activate"),
            color = colors.primary,
            content = colors.onPrimary,
            enabled = !active && draft.valid && !saver.busy,
        )
    }
}

@Composable
private fun Dish(
    repository: LolaRepository,
    article: Article?,
    /** All it holds, or `null` when nobody has reviewed it. */
    holds: List<AllergenLevel>?,
    dish: DishDraft,
    saver: Saver,
    host: AdminHost,
    change: (DishDraft?) -> Unit,
) {
    val name = article?.name ?: repository.text("article-none")
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(name, Modifier.weight(1f), fontSize = 18.sp, fontWeight = FontWeight.Bold)
            Field(
                repository.text("admin-menu-supplement"),
                dish.supplement,
                { change(dish.copy(supplement = it)) },
                Modifier.weight(0.7f).testTag("menu-supplement-$name"),
                keyboard = KeyboardType.Decimal,
            )
            IconButton(onClick = { change(null) }) {
                Icon(Icons.Filled.Close, repository.text("article-component-remove", "name" to name))
            }
        }
        if (article != null) {
            val draft = ArticleDraft.from(article, null, decimal)
            val words = when {
                holds == null -> repository.text("article-allergens-unreviewed")
                holds.isEmpty() -> repository.text("article-allergens-none")
                else -> allergenWords(repository, holds.byAllergen())
            }
            Pill(
                "${repository.text("article-allergens")}: $words",
                {
                    host.grid(
                        Grid(article.name, draft.added, draft.held) { chosen ->
                            // Keeping the grid of an article is checking its allergens.
                            val checked = draft.copy(added = chosen, reviewed = true).toArticle()
                            saver.write(listOf(Action.UpsertArticle(checked)))
                        },
                    )
                },
                Modifier.fillMaxWidth().testTag("menu-allergens-$name"),
                enabled = !saver.busy,
            )
        }
    }
}

@Composable
private fun AddDish(
    repository: LolaRepository,
    course: MenuCourse,
    offered: List<Article>,
    add: (Article) -> Unit,
) {
    var open by remember { mutableStateOf(false) }
    Box {
        Pill(
            repository.text("admin-menu-add"),
            { open = true },
            Modifier.fillMaxWidth().testTag("menu-add-${course.name}"),
            icon = Icons.Filled.Add,
        )
        DropdownMenu(open, onDismissRequest = { open = false }, containerColor = LolaThemeTokens.colors.surface) {
            offered.forEach {
                DropdownMenuItem(
                    text = { Text(it.name) },
                    onClick = {
                        open = false
                        add(it)
                    },
                    modifier = Modifier.testTag("menu-pick-${it.name}"),
                )
            }
        }
    }
}
