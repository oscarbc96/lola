package io.github.oscarbc96.lola.pairing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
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
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Role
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
    LinkPage(
        repository.text("role-title"),
        // Without the server the banner says so.
        repository.text("role-help", "address" to server).takeIf { connection.link == LinkState.ONLINE },
        banner = connection.banner,
    ) {
        Role.entries.forEach { role ->
            RoleCard(repository, role, current = role == connection.role, onClick = { choose(role) })
        }
        problem?.let { Problem(it) }
        BigButton(repository.text("back"), onDone, Modifier.testTag("back"), quiet = true)
    }
}

@Composable
private fun RoleCard(repository: LolaRepository, role: Role, current: Boolean, onClick: () -> Unit) {
    ChoiceCard(current, onClick, Modifier.fillMaxWidth().testTag("role-${role.name}")) {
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
            val tag = when {
                current -> "role-now"
                role == Role.ADMIN -> "role-with-pin"
                else -> null
            }
            tag?.let { Text(repository.text(it), fontSize = 16.sp, fontWeight = FontWeight.Bold) }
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
