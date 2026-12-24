package io.github.oscarbc96.lola.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Person
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaThemeTokens

/** Who takes this device: a name and its PIN start the shift. */
@Composable
internal fun WaiterPinScreen(
    repository: LolaRepository,
    connection: ConnectionView,
    onRoles: () -> Unit,
    onDone: () -> Unit,
) {
    val staff by repository.adminStaff.collectAsState()
    val people = staff.orEmpty()
    var picked by rememberSaveable { mutableStateOf(connection.staff) }
    val chosen = people.singleOrNull()?.id ?: picked
    // Changing the waiter can be left; without a shift there is nowhere to go back to.
    BackHandler(enabled = connection.staff != null, onBack = onDone)
    LinkPage(
        repository.text("who-title"),
        help = null,
        banner = connection.banner,
        action = { SmallButton(repository.text("who-change-role"), onRoles, Modifier.testTag("open-roles")) },
    ) {
        if (staff?.isEmpty() == true) Text(repository.text("who-empty"), fontSize = 17.sp)
        people.chunked(2).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach { person ->
                    ChoiceCard(
                        chosen == person.id,
                        { picked = person.id },
                        Modifier.weight(1f).testTag("staff-name"),
                    ) {
                        Box(
                            Modifier.heightIn(min = 64.dp).padding(8.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(person.name, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }
                if (row.size == 1) Spacer(Modifier.weight(1f))
            }
        }
        Text(repository.text("who-pin"), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
        key(chosen) {
            val entry = remember {
                PinEntry { pin -> chosen?.let { repository.ask(Action.StartShift(it, pin)) } }
            }
            PinPad(repository, repository.text("who-pin"), entry, onDone, enabled = chosen != null)
        }
    }
}

@Composable
internal fun SmallButton(text: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    Surface(
        onClick = onClick,
        modifier = modifier,
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.chip,
        contentColor = LolaThemeTokens.colors.ink,
    ) {
        Box(
            Modifier.heightIn(min = LolaMinTouchTarget).padding(horizontal = 16.dp, vertical = 8.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(text, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

/** The name of the waiter on their screens; it opens the way to change it. */
@Composable
internal fun WhoButton(repository: LolaRepository, name: String, onClick: () -> Unit) {
    val action = repository.text("who-change")
    Surface(
        onClick = onClick,
        modifier = Modifier.testTag("who").semantics { contentDescription = "$name. $action" },
        shape = RoundedCornerShape(24.dp),
        color = LolaThemeTokens.colors.surface,
        contentColor = LolaThemeTokens.colors.ink,
    ) {
        Row(
            Modifier.heightIn(min = LolaMinTouchTarget).padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Person, contentDescription = null)
            Text(name, fontSize = 17.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}
