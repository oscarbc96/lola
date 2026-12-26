package io.github.oscarbc96.lola.waiter

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.AllergenMark
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.ShownAllergies
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.AllergenIcon

internal fun LolaRepository.name(allergen: Allergen): String =
    text("allergen-" + allergen.name.lowercase())

internal fun LolaRepository.courseName(course: Course?): String = text(
    when (course) {
        null -> "section-now"
        Course.FIRST -> "course-first"
        Course.STARTERS -> "course-starters"
        Course.MAINS -> "course-mains"
        Course.EXTRA -> "course-extra"
        Course.DESSERTS -> "course-desserts"
    },
)

/** What an article has, each icon with its name, traces and options apart. Nobody checked is never said as nothing. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun AllergenList(repository: LolaRepository, marks: List<AllergenMark>?, options: List<Allergen>) {
    if (marks == null || marks.isEmpty() && options.isEmpty()) {
        Text(repository.text(if (marks == null) "clash-unknown" else "allergens-none"))
        return
    }
    val (traces, contains) = marks.partition { it.traces }
    val groups = listOf(
        "allergens-contains" to contains.map { it.allergen },
        "clash-traces" to traces.map { it.allergen },
        "allergens-option" to options,
    )
    groups.forEach { (heading, group) ->
        if (group.isEmpty()) return@forEach
        FlowRow(
            Modifier.testTag(heading).semantics(mergeDescendants = true) {},
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Text(repository.text(heading), fontWeight = FontWeight.Bold)
            group.forEach {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    AllergenIcon(it, 28.dp, Modifier.padding(end = 4.dp))
                    Text(repository.name(it))
                }
            }
        }
    }
}

/** The choices, what goes without and the note of a line, as one sentence. */
internal fun LolaRepository.detail(choices: List<String>, removed: List<String>, note: String): String =
    (choices + removed.map { text("without", "name" to it) } + note)
        .filter { it.isNotBlank() }
        .joinToString(", ")

@Composable
internal fun Header(
    repository: LolaRepository,
    title: String,
    onBack: () -> Unit,
    actions: @Composable RowScope.() -> Unit = {},
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        IconButton(onClick = onBack, modifier = Modifier.testTag("back")) {
            Icon(Icons.AutoMirrored.Filled.ArrowBack, repository.text("back"))
        }
        Text(
            title,
            Modifier.weight(1f),
            fontSize = 26.sp,
            fontWeight = FontWeight.Bold,
            // With large text on a phone a title takes two lines, which need their room.
            lineHeight = 1.2.em,
        )
        actions()
    }
}

/** What a [Choice] is for. */
internal enum class Look {
    PLAIN,

    /** One of the tabs of a [Tabs]. */
    TAB,

    /** Next to what matters more. */
    QUIET,

    /** What is hard to undo. */
    DANGER,
}

/** Where the chosen one of a few [Look.TAB] stands out. */
@Composable
internal fun Tabs(content: @Composable RowScope.() -> Unit) {
    Surface(shape = RoundedCornerShape(14.dp), color = LolaThemeTokens.colors.chip) {
        Row(Modifier.padding(4.dp), horizontalArrangement = Arrangement.spacedBy(4.dp), content = content)
    }
}

/** A button of at least a finger. A chosen one has a tick, not only another colour. */
@Composable
internal fun Choice(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    chosen: Boolean = false,
    enabled: Boolean = true,
    primary: Boolean = false,
    height: Int = LolaMinTouchTarget.value.toInt(),
    marks: List<Allergen> = emptyList(),
    look: Look = Look.PLAIN,
    size: TextUnit = 16.sp,
) {
    val colors = LolaThemeTokens.colors
    val filled = (chosen && look != Look.TAB) || primary
    val background = when {
        !enabled -> colors.disabled
        look == Look.DANGER -> colors.allergy
        look == Look.TAB && !chosen -> Color.Transparent
        look == Look.QUIET -> colors.chip
        filled -> colors.primary
        else -> colors.surface
    }
    val content = when {
        !enabled -> colors.onDisabled
        look == Look.DANGER -> colors.onAllergy
        filled -> colors.onPrimary
        else -> colors.ink
    }
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = height.dp).semantics { selected = chosen },
        shape = RoundedCornerShape(12.dp),
        color = background,
        contentColor = content,
        border = if (look == Look.PLAIN) BorderStroke(1.dp, colors.outline) else null,
    ) {
        Row(
            Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.Center,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            marks.forEach { AllergenIcon(it, 24.dp, Modifier.padding(end = 4.dp)) }
            if (chosen) Icon(Icons.Filled.Check, contentDescription = null, Modifier.size(18.dp))
            Text(text, fontSize = size, fontWeight = FontWeight.SemiBold, textAlign = TextAlign.Center)
        }
    }
}

/** The allergies of the table and their note, always in sight while there are any. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun AllergyBar(repository: LolaRepository, shown: ShownAllergies?, onClick: () -> Unit) {
    if (shown == null || (shown.allergies.isEmpty() && shown.note.isEmpty())) return
    val allergies = shown.allergies.map { it.allergen }
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth().heightIn(min = LolaMinTouchTarget).testTag("allergy-bar"),
        shape = RoundedCornerShape(12.dp),
        color = colors.allergy,
        contentColor = colors.onAllergy,
    ) {
        Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
            if (allergies.isEmpty()) Icon(Icons.Filled.Warning, contentDescription = null)
            Column(Modifier.weight(1f).padding(horizontal = 8.dp)) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    allergies.forEach { AllergenIcon(it, 28.dp, outlined = true) }
                }
                if (allergies.isNotEmpty()) {
                    val names = allergies.joinToString { repository.name(it) }
                    Text(repository.text("allergies-bar", "names" to names), fontWeight = FontWeight.Bold)
                }
                if (shown.note.isNotEmpty()) Text(shown.note, fontWeight = FontWeight.SemiBold)
            }
            Text(repository.text("allergies-change"))
        }
    }
}

/**
 * Dims what is under a panel; a tap closes it. A screen reader closes it with
 * back or its buttons, and does not stop on a button without a name.
 */
@Composable
internal fun Scrim(onClose: () -> Unit) {
    Box(
        Modifier
            .fillMaxSize()
            .background(Color.Black.copy(alpha = 0.45f))
            .pointerInput(onClose) { detectTapGestures { onClose() } },
    )
}

/**
 * A panel over the lower part of the screen. It is part of the same window, so
 * the keyboard moves it up and a screenshot has it.
 */
@Composable
internal fun Sheet(
    tag: String,
    onClose: () -> Unit,
    buttons: @Composable RowScope.() -> Unit,
    color: Color = LolaThemeTokens.colors.ground,
    content: @Composable ColumnScope.() -> Unit,
) {
    BackHandler(onBack = onClose)
    Scrim(onClose)
    BoxWithConstraints(
        Modifier.fillMaxSize().statusBarsPadding().imePadding(),
        contentAlignment = Alignment.BottomCenter,
    ) {
        Surface(
            Modifier.fillMaxWidth().heightIn(max = maxHeight).testTag(tag),
            shape = RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp),
            color = color,
            contentColor = LolaThemeTokens.colors.ink,
        ) {
            Column(Modifier.navigationBarsPadding().padding(16.dp)) {
                Column(
                    Modifier.weight(1f, fill = false),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                    content = content,
                )
                Row(
                    Modifier.fillMaxWidth().padding(PaddingValues(top = 12.dp)),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    content = buttons,
                )
            }
        }
    }
}
