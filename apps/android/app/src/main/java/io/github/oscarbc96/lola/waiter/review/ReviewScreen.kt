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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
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
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.AllergyBar
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.courseName
import io.github.oscarbc96.lola.waiter.order.AllergySheet
import io.github.oscarbc96.lola.waiter.detail
import io.github.oscarbc96.lola.waiter.warning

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
    Box(Modifier.fillMaxSize()) {
        Scaffold(
            Modifier.testTag("review-screen"),
            bottomBar = {
                Choice(
                    listOfNotNull(
                        repository.text("send"),
                        review?.let { repository.money(it.total) },
                    ).joinToString(" · "),
                    { onSend(Action.SendDraft(table, Release.FIRST)) },
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(12.dp).testTag("send"),
                    enabled = review?.canSend == true,
                    primary = true,
                    height = 60,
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
                shown.sections.forEach { section ->
                    Text(repository.courseName(section.course), fontSize = 20.sp, fontWeight = FontWeight.Bold)
                    Surface(
                        Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(12.dp),
                        color = LolaThemeTokens.colors.surface,
                    ) {
                        Column {
                            // Lines that say the same are one with a count.
                            section.lines.groupBy { same(it) }.values.forEach { Line(repository, table, it) }
                        }
                    }
                }
                Choice(repository.text("review-add"), onBack, Modifier.fillMaxWidth())
            }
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

private fun same(line: DraftLineView): Any = if (line.menu != null) {
    line.unit
} else {
    listOf(line.name, line.price, line.choices, line.removed, line.note)
}

@Composable
private fun Line(repository: LolaRepository, table: String, units: List<DraftLineView>) {
    val line = units.first()
    Row(
        Modifier
            .fillMaxWidth()
            .testTag("draft-line")
            .semantics(mergeDescendants = true) {}
            .padding(12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(line.name, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
            val menu = line.half?.let { repository.text(if (it) "menu-half" else "menu-full") }
            val detail = listOfNotNull(menu, repository.detail(line.choices, line.removed, line.note))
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
        Text("${units.size}", fontSize = 20.sp, fontWeight = FontWeight.Bold)
        if (line.menu == null) {
            val more = repository.text("add-one")
            Choice(
                "+",
                { repository.tap(Action.DraftDuplicate(table, line.unit)) },
                Modifier.semantics { contentDescription = more },
            )
        }
    }
}
