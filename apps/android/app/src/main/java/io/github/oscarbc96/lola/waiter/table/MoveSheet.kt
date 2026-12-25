package io.github.oscarbc96.lola.waiter.table

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Sheet

internal val Danger = Color(0xFF8E2115)
private val DangerGround = Color(0xFFF6E3E0)

/** Somewhere a line can go. */
internal class Target(val tag: String, val label: String, val pick: () -> Unit)

/** A way to cancel a line: one of it, or all. */
internal class Cancel(val tag: String, val label: String, val run: () -> Unit)

/** Where a line goes and, once sent, cancelling it: all of it without dragging. */
@Composable
internal fun MoveSheet(
    repository: LolaRepository,
    title: String,
    info: String,
    targets: List<Target>,
    cancels: List<Cancel> = emptyList(),
    /** Sending it out at once, over the other choices. */
    urgent: Target? = null,
    onClose: () -> Unit,
) {
    Sheet(
        tag = "move-sheet",
        onClose = onClose,
        buttons = { Choice(repository.text("cancel-back"), onClose, Modifier.weight(1f)) },
    ) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(title, fontSize = 24.sp, fontWeight = FontWeight.Bold)
            if (info.isNotEmpty()) Text(info, fontSize = 15.sp)
            urgent?.let { Wide(it.label, Amber, Dark, it.tag, it.pick) }
            if (targets.isNotEmpty()) Text(repository.text("move-when"), fontWeight = FontWeight.Bold)
            targets.chunked(2).forEach { row ->
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    row.forEach {
                        Choice(it.label, it.pick, Modifier.weight(1f).testTag(it.tag), height = 56)
                    }
                    repeat(2 - row.size) { Box(Modifier.weight(1f)) }
                }
            }
            cancels.forEach {
                Surface(
                    onClick = it.run,
                    modifier = Modifier.fillMaxWidth().testTag(it.tag),
                    shape = RoundedCornerShape(12.dp),
                    color = DangerGround,
                    contentColor = Danger,
                ) {
                    Text(it.label, Modifier.padding(18.dp), fontSize = 16.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
    }
}

/**
 * Asked only when it is hard to undo. In the same window as the screen, so a
 * screenshot has it.
 */
@Composable
internal fun Confirm(
    repository: LolaRepository,
    title: String,
    text: String,
    yes: String,
    onBack: () -> Unit,
    onYes: () -> Unit,
) {
    BackHandler(onBack = onBack)
    Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.45f)).clickable(onClick = onBack))
    Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
        Surface(
            Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(20.dp),
            color = LolaThemeTokens.colors.ground,
            contentColor = LolaThemeTokens.colors.ink,
        ) {
            Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(title, fontSize = 22.sp, fontWeight = FontWeight.Bold)
                Text(text, fontSize = 17.sp)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Choice(
                        repository.text("cancel-back"),
                        onBack,
                        Modifier.weight(1f).testTag("confirm-back"),
                        height = 56,
                    )
                    Surface(
                        onClick = onYes,
                        modifier = Modifier.weight(1f).testTag("confirm-cancel"),
                        shape = RoundedCornerShape(12.dp),
                        color = Danger,
                        contentColor = Color.White,
                    ) {
                        Box(Modifier.heightIn(min = 56.dp).padding(8.dp), contentAlignment = Alignment.Center) {
                            Text(yes, fontSize = 16.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
                        }
                    }
                }
            }
        }
    }
}
