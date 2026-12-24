package io.github.oscarbc96.lola.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.SendState
import io.github.oscarbc96.lola.core.UnitView
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner

/** What a table has ordered, section by section, and what is not sent yet. */
@Composable
internal fun TableScreen(
    repository: LolaRepository,
    table: String,
    banner: String?,
    onBack: () -> Unit,
) {
    val flow = remember(table) { repository.table(table) }
    val view by flow.collectAsState()
    Scaffold(Modifier.testTag("table-screen")) { padding ->
        Column(
            Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val shown = view
            Row(verticalAlignment = Alignment.CenterVertically) {
                IconButton(onClick = onBack) {
                    Icon(Icons.AutoMirrored.Filled.ArrowBack, repository.text("back"))
                }
                if (shown != null) {
                    Text(
                        repository.text("table-title", "name" to shown.name),
                        fontSize = 28.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
            banner?.let { ConnectionBanner(it) }
            if (shown == null) return@Column
            if (shown.send == SendState.UNSENT) {
                ConnectionBanner(repository.text("order-unsent"))
            }
            if (shown.now.isEmpty() && shown.sections.isEmpty()) {
                Text(repository.text("table-empty"))
            }
            if (shown.now.isNotEmpty()) {
                Section(repository, repository.text("section-now"), shown.now)
            }
            shown.sections.filter { it.units.isNotEmpty() }.forEach { section ->
                Section(repository, repository.text(courseName(section.course)), section.units)
            }
        }
    }
}

private fun courseName(course: Course): String = when (course) {
    Course.FIRST -> "course-first"
    Course.STARTERS -> "course-starters"
    Course.MAINS -> "course-mains"
    Course.EXTRA -> "course-extra"
    Course.DESSERTS -> "course-desserts"
}

@Composable
private fun Section(repository: LolaRepository, title: String, units: List<UnitView>) {
    Text(title, fontSize = 20.sp, fontWeight = FontWeight.Bold)
    Surface(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.surface,
    ) {
        Column { units.forEach { UnitRow(repository, it) } }
    }
}

@Composable
private fun UnitRow(repository: LolaRepository, unit: UnitView) {
    Column(Modifier.fillMaxWidth().testTag("unit-row").padding(12.dp)) {
        Text(unit.name, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
        val detail = (unit.choices + unit.removed.map { "- $it" } + unit.note)
            .filter { it.isNotBlank() }
            .joinToString(", ")
        if (detail.isNotEmpty()) Text(detail)
        val state = when (unit.send) {
            SendState.SENT -> null
            SendState.SENDING -> "table-sending"
            SendState.UNSENT -> "table-unsent"
        }
        if (state != null) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (unit.send == SendState.UNSENT) {
                    Icon(Icons.Filled.Warning, contentDescription = null, Modifier.size(16.dp))
                }
                Text(repository.text(state), fontWeight = FontWeight.SemiBold)
            }
        }
    }
}
