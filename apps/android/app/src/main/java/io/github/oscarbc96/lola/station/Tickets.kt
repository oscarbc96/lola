package io.github.oscarbc96.lola.station

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.StationLine
import io.github.oscarbc96.lola.core.StationTicket
import io.github.oscarbc96.lola.core.UnitState
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import java.text.DateFormat
import java.util.Date

private val CARD_WIDTH = 300.dp

/** What is not for now. */
private val Grey = Color(0xFFA3B3AB)
private val Clash = Color(0xFFFFB3A9)
private val Done = Color(0xFF6FE0B5)

@Composable
internal fun Heading(text: String) = Text(text, fontSize = 22.sp, fontWeight = FontWeight.Bold)

/** Cards in reading order. Not lazy: what a station has at once is little. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun Tickets(tickets: List<StationTicket>, card: @Composable (StationTicket) -> Unit) {
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        tickets.forEach { card(it) }
    }
}

@Composable
internal fun NoticeRow(text: String, seen: String, onSeen: () -> Unit) {
    Surface(
        modifier = Modifier.fillMaxWidth().testTag("notice"),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.amber,
        contentColor = LolaLight.ink,
    ) {
        Row(Modifier.padding(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.Filled.Warning, contentDescription = null)
            Text(
                text,
                Modifier.weight(1f).padding(horizontal = 12.dp),
                fontSize = 20.sp,
                fontWeight = FontWeight.Bold,
            )
            Button(
                onClick = onSeen,
                modifier = Modifier.widthIn(min = 110.dp).heightIn(min = 56.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = LolaLight.ink,
                    contentColor = Color.White,
                ),
            ) { Text(seen, fontSize = 18.sp) }
        }
    }
}

@Composable
private fun Card(tag: String, stale: Boolean = false, content: @Composable () -> Unit) {
    Surface(
        modifier = Modifier.width(CARD_WIDTH).testTag(tag),
        shape = RoundedCornerShape(14.dp),
        color = if (stale) LolaThemeTokens.colors.amber else LolaThemeTokens.colors.surface,
        contentColor = if (stale) LolaLight.ink else LolaThemeTokens.colors.ink,
    ) {
        Column { content() }
    }
}

@Composable
internal fun TicketCard(
    repository: LolaRepository,
    ticket: StationTicket,
    onLine: (StationLine) -> Unit,
    onFinish: () -> Unit,
    onSeen: () -> Unit,
) {
    Card("ticket-${ticket.tableName}") {
        // Amber when something happened to the ticket.
        val changed = ticket.banner != null
        val colors = LolaThemeTokens.colors
        val head = if (changed) LolaLight.ink else Color.Unspecified
        Column(Modifier.background(if (changed) colors.amber else colors.outline)) {
            Row(
                Modifier.fillMaxWidth().padding(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    ticket.title,
                    Modifier.weight(1f),
                    color = head,
                    fontSize = 34.sp,
                    fontWeight = FontWeight.Bold,
                )
                Column(horizontalAlignment = Alignment.End) {
                    Text(ticket.minutesLabel, color = head, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                    ticket.who?.let { Text(it, color = head, fontSize = 14.sp) }
                }
            }
            ticket.banner?.let {
                Row(
                    Modifier.padding(start = 12.dp, end = 12.dp, bottom = 10.dp).testTag("ticket-banner"),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Icon(Icons.Filled.Warning, contentDescription = null, tint = head)
                    Text(it, color = head, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
        ticket.lateTakenAt?.let {
            val time = DateFormat.getTimeInstance(DateFormat.SHORT).format(Date(it))
            Text(
                repository.text("station-taken-at", "time" to time),
                Modifier.padding(start = 12.dp, top = 8.dp).testTag("late"),
                color = LolaThemeTokens.colors.amber,
                fontWeight = FontWeight.Bold,
            )
        }
        ticket.allergyLabel?.let { Allergy(it) }
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(ticket.linesTitle, fontSize = 15.sp, fontWeight = FontWeight.Bold)
            ticket.lines.forEach { line ->
                val tap = if (line.state == UnitState.CANCELLED) {
                    Modifier
                } else {
                    Modifier.clickable(role = Role.Button) { onLine(line) }
                }
                val cooking = if (line.state == UnitState.PREPARING) {
                    Modifier.background(colors.outline, RoundedCornerShape(8.dp)).padding(horizontal = 8.dp)
                } else {
                    Modifier
                }
                Line(line, tap.then(cooking).testTag("line"))
            }
            Later(ticket)
            if (ticket.cancelled.isNotEmpty()) {
                Button(
                    onClick = onSeen,
                    modifier = Modifier.fillMaxWidth().heightIn(min = 60.dp),
                    shape = RoundedCornerShape(10.dp),
                    colors = ButtonDefaults.buttonColors(
                        containerColor = colors.amber,
                        contentColor = LolaLight.ink,
                    ),
                ) { Text(repository.text("station-seen-cancelled"), fontSize = 18.sp) }
            } else {
                Button(
                    onClick = onFinish,
                    modifier = Modifier.fillMaxWidth().heightIn(min = 60.dp),
                    shape = RoundedCornerShape(10.dp),
                ) {
                    Icon(Icons.Filled.Check, contentDescription = null)
                    Text(repository.text("station-finish"), Modifier.padding(start = 8.dp), fontSize = 18.sp)
                }
            }
        }
    }
}

/** A table with nothing out yet. */
@Composable
internal fun UpcomingCard(ticket: StationTicket) {
    Card("upcoming-${ticket.tableName}") {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(ticket.title, fontSize = 24.sp, fontWeight = FontWeight.Bold)
            ticket.allergyLabel?.let { Allergy(it) }
            Later(ticket)
        }
    }
}

@Composable
private fun Later(ticket: StationTicket) {
    val title = ticket.laterTitle ?: return
    Column(Modifier.testTag("waiting"), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(title, color = Grey, fontSize = 15.sp, fontWeight = FontWeight.Bold)
        ticket.later.forEach { Line(it, Modifier, Grey) }
    }
}

@Composable
private fun Allergy(label: String) {
    Row(
        Modifier
            .fillMaxWidth()
            .background(LolaThemeTokens.colors.allergy)
            .padding(10.dp)
            .testTag("allergy"),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(Icons.Filled.Warning, contentDescription = null, tint = Color.White)
        Text(label, color = Color.White, fontSize = 18.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun Line(line: StationLine, modifier: Modifier, color: Color = Color.Unspecified) {
    val cancelled = line.state == UnitState.CANCELLED
    val done = line.state == UnitState.READY || cancelled
    Row(
        modifier.fillMaxWidth().heightIn(min = 48.dp).padding(vertical = 4.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        val text = if (done) Grey else color
        Text(line.quantity.toString(), color = text, fontSize = 23.sp, fontWeight = FontWeight.Bold)
        Column(Modifier.weight(1f)) {
            Text(
                line.name,
                color = text,
                fontSize = 23.sp,
                textDecoration = if (done) TextDecoration.LineThrough else null,
            )
            if (line.detail.isNotEmpty()) Text(line.detail, color = text, fontSize = 16.sp)
            if (line.note.isNotEmpty()) {
                Text(line.note, color = LolaThemeTokens.colors.amber, fontSize = 16.sp)
            }
            line.clashLabel?.let {
                Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    Icon(Icons.Filled.Warning, contentDescription = null, tint = Clash)
                    Text(it, color = Clash, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                }
            }
            line.sendLabel?.let { Text(it, color = Grey, fontSize = 14.sp) }
        }
        line.stateLabel?.let { Text(it, color = Done, fontSize = 15.sp, fontWeight = FontWeight.Bold) }
    }
}

/** Prepared and not taken yet. */
@Composable
internal fun ReadyCard(repository: LolaRepository, ticket: StationTicket, onUndo: () -> Unit) {
    Card("ready-${ticket.tableName}", ticket.stale) {
        val stale = if (ticket.stale) Modifier.testTag("stale-${ticket.tableName}") else Modifier
        Column(stale.padding(12.dp)) {
            Row(Modifier.fillMaxWidth()) {
                Text(ticket.title, Modifier.weight(1f), fontSize = 24.sp, fontWeight = FontWeight.Bold)
                Text(ticket.agoLabel, fontSize = 15.sp)
            }
            Text(ticket.lines.joinToString { "${it.quantity} ${it.name}" }, fontSize = 17.sp)
            TextButton(
                onClick = onUndo,
                modifier = Modifier.heightIn(min = 48.dp).testTag("ready-undo-${ticket.tableName}"),
                colors = ButtonDefaults.textButtonColors(
                    contentColor = if (ticket.stale) LolaLight.ink else LolaThemeTokens.colors.amber,
                ),
            ) {
                Text(repository.text("station-not-yet"), textDecoration = TextDecoration.Underline)
            }
        }
    }
}
