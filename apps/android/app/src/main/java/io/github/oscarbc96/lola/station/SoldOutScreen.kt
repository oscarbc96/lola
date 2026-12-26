package io.github.oscarbc96.lola.station

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.SoldOutItem
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.theme.LolaDark
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaTheme
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import java.text.Normalizer
import kotlinx.coroutines.launch

private const val FEW = 5

/** Without accents or case, to find "pasti" in "Pastís". */
private fun plain(text: String) =
    Normalizer.normalize(text, Normalizer.Form.NFD).replace(Regex("\\p{M}+"), "").lowercase()

@Composable
private fun items(repository: LolaRepository, station: Station): List<SoldOutItem> {
    val view by repository.soldOut.collectAsState()
    return view?.items.orEmpty().filter { it.station == station }
}

@Composable
private fun setter(repository: LolaRepository): (String, Availability) -> Unit {
    val scope = rememberCoroutineScope()
    return { article, availability ->
        scope.launch { repository.act(Action.SetSoldOut(article, availability)) }
    }
}

/** What the station has run out of, or is about to. */
@Composable
internal fun SoldOutList(
    repository: LolaRepository,
    station: Station,
    modifier: Modifier,
    onAdd: () -> Unit,
) {
    val set = setter(repository)
    Column(modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                repository.text("sold-out"),
                Modifier.weight(1f),
                fontSize = 22.sp,
                fontWeight = FontWeight.Bold,
            )
            Button(
                onClick = onAdd,
                modifier = Modifier.size(56.dp).testTag("sold-out-open"),
                shape = RoundedCornerShape(10.dp),
                contentPadding = PaddingValues(0.dp),
            ) {
                Icon(Icons.Filled.Add, contentDescription = repository.text("sold-out-add"))
            }
        }
        items(repository, station).filter { it.availability != Availability.Available }.forEach {
            Surface(
                onClick = { set(it.article, Availability.Available) },
                modifier = Modifier.fillMaxWidth().testTag("restock-${it.article}"),
                shape = RoundedCornerShape(10.dp),
                color = if (it.availability is Availability.Left) {
                    LolaThemeTokens.colors.surface
                } else {
                    LolaLight.surface
                },
                contentColor = if (it.availability is Availability.Left) {
                    LolaThemeTokens.colors.amber
                } else {
                    LolaLight.onDangerContainer
                },
            ) {
                Column(Modifier.padding(10.dp)) {
                    Text(it.name, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                    if (it.availability is Availability.Left) Text(it.label.orEmpty())
                    Text(repository.text("sold-out-restock"), fontWeight = FontWeight.Bold)
                }
            }
        }
    }
}

/** The way to the screen of what has run out, saying how much of it there is. */
@Composable
internal fun SoldOutButton(repository: LolaRepository, station: Station, onClick: () -> Unit) {
    val count = items(repository, station).count { it.availability != Availability.Available }
    Button(
        onClick = onClick,
        modifier = Modifier.heightIn(min = 56.dp).testTag("sold-out-open"),
        shape = RoundedCornerShape(10.dp),
    ) {
        Text(repository.text("sold-out-button", "count" to count.toString()), fontSize = 18.sp)
    }
}

/** The whole card of the station, to mark what has run out. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun SoldOutScreen(
    repository: LolaRepository,
    station: Station,
    modifier: Modifier,
    onDone: () -> Unit,
) {
    BackHandler(onBack = onDone)
    val set = setter(repository)
    var search by rememberSaveable { mutableStateOf("") }
    var asking by rememberSaveable { mutableStateOf<String?>(null) }
    val all = items(repository, station)
    val found = all.filter { plain(it.name).contains(plain(search.trim())) }

    Column(
        modifier.testTag("sold-out-screen").verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        SoldOutHeader(repository, search, onSearch = { search = it }, onDone)
        if (all.isNotEmpty() && found.isEmpty()) Text(repository.text("sold-out-none"))
        found.groupBy { it.category }.forEach { (category, list) ->
            Text(category, fontSize = 20.sp, fontWeight = FontWeight.Bold)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                list.forEach { item ->
                    val available = item.availability == Availability.Available
                    val few = item.availability is Availability.Left
                    Surface(
                        onClick = {
                            if (item.availability == Availability.SoldOut) {
                                set(item.article, Availability.Available)
                            } else {
                                asking = item.article
                            }
                        },
                        modifier = Modifier
                            .width(220.dp)
                            .heightIn(min = 80.dp)
                            .testTag("article-${item.article}"),
                        shape = RoundedCornerShape(10.dp),
                        color = if (available || few) {
                            LolaThemeTokens.colors.surface
                        } else {
                            LolaLight.dangerContainer
                        },
                        contentColor = when {
                            few -> LolaThemeTokens.colors.amber
                            available -> LolaDark.ink
                            else -> LolaLight.onDangerContainer
                        },
                    ) {
                        Column(Modifier.padding(12.dp)) {
                            Text(item.name, fontSize = 19.sp, fontWeight = FontWeight.SemiBold)
                            item.label?.let { Text(it, fontSize = 14.sp) }
                        }
                    }
                }
            }
        }
    }
    all.firstOrNull { it.article == asking }?.let { item ->
        Ask(repository, item, onClose = { asking = null }) {
            set(item.article, it)
            asking = null
        }
    }
}

/** The title, the search and the way back: in one row if they fit. */
@Composable
private fun SoldOutHeader(
    repository: LolaRepository,
    search: String,
    onSearch: (String) -> Unit,
    onDone: () -> Unit,
) {
    val title = @Composable { modifier: Modifier, lineHeight: TextUnit ->
        Text(
            repository.text("sold-out-title"),
            modifier,
            fontSize = 30.sp,
            fontWeight = FontWeight.Bold,
            lineHeight = lineHeight,
        )
    }
    val field = @Composable { modifier: Modifier ->
        OutlinedTextField(
            value = search,
            onValueChange = onSearch,
            modifier = modifier,
            label = { Text(repository.text("search")) },
            singleLine = true,
        )
    }
    val done = @Composable {
        Button(
            onClick = onDone,
            modifier = Modifier.heightIn(min = 56.dp).testTag("sold-out-done"),
        ) { Text(repository.text("done"), fontSize = 18.sp) }
    }
    BoxWithConstraints {
        // The padding of the screen is already taken from this width.
        if (maxWidth < NARROW - 32.dp) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                // It may take two lines here.
                title(Modifier, 1.2.em)
                Row(
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    field(Modifier.weight(1f))
                    done()
                }
            }
        } else {
            Row(
                horizontalArrangement = Arrangement.spacedBy(16.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                title(Modifier.weight(1f), TextUnit.Unspecified)
                field(Modifier)
                done()
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Ask(
    repository: LolaRepository,
    item: SoldOutItem,
    onClose: () -> Unit,
    onAnswer: (Availability) -> Unit,
) {
    var more by remember { mutableStateOf(false) }
    var typed by remember { mutableStateOf("") }
    Dialog(onDismissRequest = onClose) {
        LolaTheme(darkTheme = false) {
            Surface(
                modifier = Modifier.widthIn(max = 560.dp).testTag("sold-out-confirm"),
                shape = RoundedCornerShape(16.dp),
                color = LolaLight.ground,
                contentColor = LolaLight.ink,
            ) {
                Column(
                    Modifier.verticalScroll(rememberScrollState()).padding(20.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            repository.text("sold-out-ask", "name" to item.name),
                            Modifier.weight(1f),
                            fontSize = 24.sp,
                            fontWeight = FontWeight.Bold,
                        )
                        IconButton(onClick = onClose) {
                            Icon(Icons.Filled.Close, contentDescription = repository.text("close"))
                        }
                    }
                    Text(item.warning ?: repository.text("sold-out-stops"), fontSize = 16.sp)
                    Button(
                        onClick = { onAnswer(Availability.SoldOut) },
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(min = 72.dp)
                            .testTag("sold-out-gone"),
                        shape = RoundedCornerShape(12.dp),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = LolaLight.onDangerContainer,
                            contentColor = LolaLight.onAllergy,
                        ),
                    ) { Text(repository.text("sold-out-now"), fontSize = 22.sp) }
                    Text(repository.text("sold-out-some"), fontWeight = FontWeight.Bold)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        (1..FEW).forEach { count ->
                            OutlinedButton(
                                onClick = { onAnswer(Availability.Left(count.toUInt())) },
                                modifier = Modifier.heightIn(min = 56.dp).testTag("left-$count"),
                            ) { Text(count.toString(), fontSize = 20.sp) }
                        }
                        OutlinedButton(
                            onClick = { more = true },
                            modifier = Modifier.heightIn(min = 56.dp).testTag("left-more"),
                        ) { Text("+", fontSize = 20.sp) }
                    }
                    if (more) {
                        val count = typed.toUIntOrNull()?.takeIf { it > 0u }
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            OutlinedTextField(
                                value = typed,
                                onValueChange = { typed = it.filter(Char::isDigit).take(3) },
                                modifier = Modifier.weight(1f),
                                label = { Text(repository.text("sold-out-how-many")) },
                                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                                singleLine = true,
                            )
                            Button(
                                onClick = { count?.let { onAnswer(Availability.Left(it)) } },
                                enabled = count != null,
                                modifier = Modifier.heightIn(min = 56.dp),
                            ) { Text(repository.text("sold-out-save")) }
                        }
                    }
                }
            }
        }
    }
}
