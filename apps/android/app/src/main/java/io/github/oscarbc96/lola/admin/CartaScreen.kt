package io.github.oscarbc96.lola.admin

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner
import java.text.DecimalFormatSymbols
import java.text.Normalizer
import kotlinx.coroutines.launch

/** The strip of each family, in the order of the families. */
private val TINTS = listOf(
    0xFFFFE9A8, 0xFFCFE6F5, 0xFFF9D3C4, 0xFFE3D3C2, 0xFFE5D6F2, 0xFFFFE0B8,
    0xFFD3EBC4, 0xFFF5CCCB, 0xFFC9E3F0, 0xFFF0D3E6, 0xFFE6C3CF, 0xFFF3EDB8,
).map(::Color)

private val MARKS = Regex("\\p{Mn}+")

/** Without capitals or accents, to search. */
private fun plain(text: String) = Normalizer.normalize(text.lowercase(), Normalizer.Form.NFD).replace(MARKS, "")

/** The separator the prices are typed with. */
internal val decimal: Char get() = DecimalFormatSymbols.getInstance().decimalSeparator

/** Every article, by family, with what is left of it. */
@Composable
internal fun CartaScreen(
    repository: LolaRepository,
    connection: ConnectionView,
    writes: AdminWrites,
    onOpen: (Editing) -> Unit,
    askPin: (() -> Unit) -> Unit,
) {
    val articles by repository.adminArticles.collectAsState()
    val soldOut by repository.soldOut.collectAsState()
    var search by rememberSaveable { mutableStateOf("") }
    var family by rememberSaveable { mutableStateOf<String?>(null) }
    var problem by rememberSaveable { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    val all = articles ?: return
    val left = soldOut?.items.orEmpty().associate { it.article to it.availability }
    val families = all.map { it.category }.distinct()
    val shown = all.filter {
        (family == null || it.category == family) && plain(it.name).contains(plain(search.trim()))
    }

    // What is left is not only of administration: it needs no session and waits without the server.
    fun toggle(article: Article, available: Boolean) {
        val to = if (available) Availability.Available else Availability.SoldOut
        scope.launch {
            val result = repository.act(Action.SetSoldOut(article.id, to))
            problem = (result as? ActResult.Refused)?.let { repository.refusal(it.refusal) }
        }
    }

    Box(Modifier.fillMaxSize()) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Field(
                repository.text("article-search"),
                search,
                { search = it },
                Modifier.padding(horizontal = 16.dp).testTag("article-search"),
            )
            LazyRow(
                contentPadding = PaddingValues(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(listOf<String?>(null) + families) { name ->
                    FilterChip(
                        selected = family == name,
                        onClick = { family = name },
                        label = { Text(name ?: repository.text("article-all"), fontSize = 16.sp) },
                        modifier = Modifier.heightIn(min = 48.dp),
                    )
                }
            }
            problem?.let { ConnectionBanner(it, Modifier.padding(horizontal = 16.dp)) }
            // Changes the server said no to after they were sent.
            connection.problems.firstOrNull { it.table == null }?.let { refused ->
                Column(Modifier.padding(horizontal = 16.dp)) {
                    ConnectionBanner(repository.text("admin-not-saved"))
                    Pill(
                        repository.text("admin-understood"),
                        { scope.launch { repository.act(Action.Dismiss(refused.command)) } },
                    )
                }
            }
            LazyColumn(
                contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 96.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                if (shown.isEmpty()) {
                    item {
                        Text(
                            repository.text("article-none"),
                            Modifier.fillParentMaxWidth().padding(24.dp),
                            textAlign = TextAlign.Center,
                        )
                    }
                }
                items(shown, key = { it.id }) { article ->
                    val availability = left[article.id]
                    ArticleRow(
                        repository,
                        article,
                        availability,
                        TINTS[families.indexOf(article.category) % TINTS.size],
                        onOpen = { onOpen(Editing.of(article, availability, decimal)) },
                        onToggle = { toggle(article, it) },
                    )
                }
            }
        }
        ExtendedFloatingActionButton(
            onClick = { onOpen(Editing.new(repository.newId(), family ?: families.firstOrNull().orEmpty())) },
            modifier = Modifier.align(Alignment.BottomEnd).padding(16.dp).testTag("article-new"),
            containerColor = LolaThemeTokens.colors.primary,
            contentColor = LolaThemeTokens.colors.onPrimary,
        ) {
            Icon(Icons.Filled.Add, contentDescription = null)
            Text(repository.text("article-add"), Modifier.padding(start = 8.dp), fontWeight = FontWeight.Bold)
        }
    }
}

@Composable
private fun ArticleRow(
    repository: LolaRepository,
    article: Article,
    availability: Availability?,
    tint: Color,
    onOpen: () -> Unit,
    onToggle: (Boolean) -> Unit,
) {
    val colors = LolaThemeTokens.colors
    val soldOut = availability == Availability.SoldOut
    val notes = articleNotes(article.reviewed, availability).map { (id, args) ->
        repository.text(id, *args.toList().toTypedArray())
    }
    val toggle = repository.text("article-available", "name" to article.name)
    Surface(shape = RoundedCornerShape(14.dp), color = colors.surface, contentColor = colors.ink) {
        Row(Modifier.height(IntrinsicSize.Min), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.width(8.dp).fillMaxHeight().background(tint))
            Column(
                Modifier
                    .weight(1f)
                    .heightIn(min = 68.dp)
                    .testTag("article-row")
                    .clickable(onClick = onOpen)
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.Center,
            ) {
                Text(article.name, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text(
                    (listOf(repository.money(article.price)) + notes).joinToString(" · "),
                    fontSize = 15.sp,
                    color = if (soldOut) colors.onDangerContainer else colors.onDisabled,
                )
            }
            Switch(
                checked = !soldOut,
                onCheckedChange = onToggle,
                modifier = Modifier.padding(horizontal = 12.dp).semantics { contentDescription = toggle },
            )
        }
    }
}
