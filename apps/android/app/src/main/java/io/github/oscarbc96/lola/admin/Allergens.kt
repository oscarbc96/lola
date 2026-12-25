package io.github.oscarbc96.lola.admin

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Presence
import io.github.oscarbc96.lola.core.mergedAllergens
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.AllergenIcon
import io.github.oscarbc96.lola.ui.allergensInOrder

private val Allergen.textId get() = "allergen-${name.lowercase()}"

private fun Presence.textId() = when (this) {
    Presence.CONTAINS -> "allergen-contains"
    Presence.TRACES -> "allergen-traces"
}

/** "Gluten, Llet (Traces)": the allergens of `levels` in words. */
internal fun allergenWords(repository: LolaRepository, levels: Map<Allergen, Presence>): String =
    allergensInOrder.mapNotNull { allergen ->
        levels[allergen]?.let { presence ->
            val name = repository.text(allergen.textId)
            if (presence == Presence.TRACES) "$name (${repository.text(presence.textId())})" else name
        }
    }.joinToString(", ")

/** Each allergen of `levels` with its drawing and name. */
@Composable
internal fun AllergenLines(repository: LolaRepository, levels: Map<Allergen, Presence>) {
    allergensInOrder.filter { it in levels }.forEach { allergen ->
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AllergenIcon(allergen, 30.dp)
            Text(allergenWords(repository, levels.filterKeys { it == allergen }), fontSize = 16.sp)
        }
    }
}

/** The grid of the 14 over the screen. Only its button keeps what was chosen. */
@Composable
internal fun AllergenSheet(
    repository: LolaRepository,
    name: String,
    start: Map<Allergen, Presence>,
    held: List<List<AllergenLevel>>,
    onClose: () -> Unit,
    onDone: (Map<Allergen, Presence>) -> Unit,
) {
    val colors = LolaThemeTokens.colors
    var chosen by rememberSaveable { mutableStateOf(HashMap(start)) }
    Scrim(repository.text("allergen-close"), onClose) {
        Box(Modifier.fillMaxSize().padding(top = 48.dp), contentAlignment = Alignment.BottomCenter) {
            Surface(
                Modifier.fillMaxWidth(),
                RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp),
                colors.surface,
                colors.ink,
            ) {
                Column(
                    Modifier.verticalScroll(rememberScrollState()).navigationBarsPadding().padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        repository.text("article-component-allergens", "name" to name),
                        Modifier.semantics { heading() },
                        fontSize = 24.sp,
                        fontWeight = FontWeight.Bold,
                    )
                    Text(repository.text("allergen-help"))
                    allergensInOrder.chunked(4).forEach { row ->
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            row.forEach { allergen ->
                                Tile(repository, allergen, chosen[allergen], Modifier.weight(1f)) {
                                    chosen = HashMap(chosen.tapped(allergen))
                                }
                            }
                            repeat(4 - row.size) { Box(Modifier.weight(1f)) }
                        }
                    }
                    // "None" only when neither what is chosen nor a component or an option holds any.
                    val none = mergedAllergens(chosen.levels(), held).isEmpty()
                    Pill(
                        repository.text(if (none) "article-allergens-none" else "allergen-done"),
                        { onDone(chosen) },
                        Modifier.fillMaxWidth().testTag("allergen-done"),
                        color = colors.primary,
                        content = colors.onPrimary,
                    )
                }
            }
        }
    }
}

@Composable
private fun Tile(
    repository: LolaRepository,
    allergen: Allergen,
    presence: Presence?,
    modifier: Modifier,
    onTap: () -> Unit,
) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onTap,
        // Traces are dashed, so that they do not differ from "contains" by colour alone.
        modifier = modifier
            .heightIn(min = 104.dp)
            .testTag("allergen-${allergen.name}")
            .drawWithContent {
                drawContent()
                if (presence == Presence.TRACES) dashedBorder(colors.primary)
            },
        shape = RoundedCornerShape(14.dp),
        color = if (presence == Presence.CONTAINS) colors.chip else colors.ground,
        contentColor = colors.ink,
        border = if (presence == Presence.CONTAINS) BorderStroke(3.dp, colors.primary) else null,
    ) {
        Column(
            Modifier.padding(horizontal = 2.dp, vertical = 8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(5.dp),
        ) {
            AllergenIcon(allergen, 42.dp)
            Text(
                repository.text(allergen.textId),
                fontSize = 14.sp,
                lineHeight = 16.sp,
                fontWeight = FontWeight.Bold,
                textAlign = TextAlign.Center,
            )
            presence?.let {
                Text(repository.text(it.textId()), fontSize = 13.sp, color = colors.primary)
            }
        }
    }
}

private fun DrawScope.dashedBorder(color: Color) {
    val width = 3.dp.toPx()
    drawRoundRect(
        color,
        topLeft = Offset(width / 2, width / 2),
        size = Size(size.width - width, size.height - width),
        cornerRadius = CornerRadius(14.dp.toPx() - width / 2),
        style = Stroke(width, pathEffect = PathEffect.dashPathEffect(floatArrayOf(8.dp.toPx(), 6.dp.toPx()))),
    )
}
