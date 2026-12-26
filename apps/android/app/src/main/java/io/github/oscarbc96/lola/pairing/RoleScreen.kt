package io.github.oscarbc96.lola.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.painter.Painter
import androidx.compose.ui.graphics.vector.rememberVectorPainter
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.R
import io.github.oscarbc96.lola.admin.Confirm
import io.github.oscarbc96.lola.admin.ConfirmDialog
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.shift.shiftOn
import kotlinx.coroutines.launch

/** The id of the name of a role in the catalog. */
internal val Role.nameId: String
    get() = when (this) {
        Role.WAITER -> "role-waiter"
        Role.KITCHEN -> "role-kitchen"
        Role.BAR -> "role-bar"
        Role.ADMIN -> "role-admin"
    }

@Composable
internal fun Role.icon(): Painter = when (this) {
    Role.WAITER -> rememberVectorPainter(Icons.Filled.Person)
    Role.KITCHEN -> painterResource(R.drawable.ic_kitchen)
    Role.BAR -> painterResource(R.drawable.ic_bar)
    Role.ADMIN -> rememberVectorPainter(Icons.Filled.Settings)
}

/** What this device is for. Administration asks for its PIN. */
@Composable
internal fun RoleScreen(repository: LolaRepository, connection: ConnectionView, onDone: () -> Unit) {
    val scope = rememberCoroutineScope()
    val roles = remember { RoleController(repository::ask) }
    val problem by roles.problem.collectAsState()
    var busy by remember { mutableStateOf(false) }
    var askingPin by rememberSaveable { mutableStateOf(false) }
    val server by produceState("") { value = repository.server()?.address.orEmpty() }
    if (askingPin) {
        AdminPinScreen(repository, roles::openAdministration, onBack = { askingPin = false }, onOpen = onDone)
        return
    }
    var ending by rememberSaveable { mutableStateOf(false) }
    BackHandler(onBack = onDone)
    val choose = { role: Role ->
        if (!busy) {
            busy = true
            scope.launch {
                when (roles.choose(role, connection.role)) {
                    RoleOutcome.CHANGED -> onDone()
                    RoleOutcome.NEEDS_PIN -> askingPin = true
                    RoleOutcome.REFUSED -> Unit
                }
                busy = false
            }
        }
    }
    Box(Modifier.fillMaxSize()) {
        LinkPage(
            repository.text("role-title"),
            // Without the server the banner says so.
            repository.text("role-help", "address" to server).takeIf { connection.link == LinkState.ONLINE },
            banner = connection.banner,
        ) {
            Role.entries.forEach { role ->
                RoleCard(repository, role, connection.role, onClick = { choose(role) })
            }
            problem?.let { Problem(it) }
            if (connection.shiftOn) {
                BigButton(repository.text("shift-end"), { ending = true }, Modifier.testTag("shift-end"))
            }
            BigButton(repository.text("back"), onDone, Modifier.testTag("back"), quiet = true)
        }
        if (ending && connection.shiftOn) {
            EndShiftDialog(
                repository,
                connection,
                onEnd = {
                    repository.tap(Action.EndShift)
                    onDone()
                },
                onTables = onDone,
                onClose = { ending = false },
            )
        }
    }
}

/**
 * Says what still waits to be sent: it goes later, with the name it was taken
 * with. With a half-written order it goes to the tables instead of ending.
 */
@Composable
private fun EndShiftDialog(
    repository: LolaRepository,
    connection: ConnectionView,
    onEnd: () -> Unit,
    onTables: () -> Unit,
    onClose: () -> Unit,
) {
    val end = shiftEnd(connection)
    val text = end.said.joinToString("\n\n") { said ->
        said.count?.let { repository.text(said.id, "count" to it.toString()) } ?: repository.text(said.id)
    }
    ConfirmDialog(
        Confirm(
            repository.text("shift-end-title", "name" to connection.staffName.orEmpty()),
            text,
            repository.text(if (end.ends) "shift-end" else "shift-end-tables"),
            danger = false,
            run = if (end.ends) onEnd else onTables,
        ),
        repository.text("admin-cancel"),
        onClose,
    )
}

@Composable
private fun RoleCard(repository: LolaRepository, role: Role, current: Role?, onClick: () -> Unit) {
    ChoiceCard(role == current, onClick, Modifier.fillMaxWidth().testTag("role-${role.name}")) {
        Row(
            Modifier.heightIn(min = 92.dp).padding(16.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(role.icon(), contentDescription = null, Modifier.size(28.dp))
            Column(Modifier.weight(1f)) {
                Text(repository.text(role.nameId), fontSize = 22.sp, fontWeight = FontWeight.Bold)
                Text(repository.text("${role.nameId}-detail"), fontSize = 16.sp)
            }
            Column(horizontalAlignment = Alignment.End) {
                roleTags(role, current).forEach {
                    Text(repository.text(it), fontSize = 16.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
    }
}

@Composable
internal fun AdminPinScreen(
    repository: LolaRepository,
    open: suspend (String) -> String?,
    onBack: () -> Unit,
    onOpen: () -> Unit,
) {
    BackHandler(onBack = onBack)
    LinkPage(repository.text("admin-pin-title"), repository.text("admin-pin-help")) {
        PinPad(
            repository,
            repository.text("admin-pin-title"),
            remember { PinEntry(open) },
            onOpen,
            back = BackKey(repository.text("back"), onBack),
        )
    }
}

/** The dots, the keys and the button that asks. */
@Composable
internal fun PinPad(
    repository: LolaRepository,
    label: String,
    entry: PinEntry,
    onRight: () -> Unit,
    enabled: Boolean = true,
    back: BackKey? = null,
) {
    val scope = rememberCoroutineScope()
    val state by entry.state.collectAsState()
    PinDots(state.length, label)
    state.error?.let { Problem(it, Modifier.testTag("pin-error")) }
    Keypad(repository.text("key-erase"), enabled && !state.busy, entry::press, entry::erase, back)
    BigButton(
        repository.text("pin-enter"),
        { scope.launch { if (entry.enter()) onRight() } },
        Modifier.testTag("pin-enter"),
        enabled = enabled && state.complete && !state.busy,
    )
}
