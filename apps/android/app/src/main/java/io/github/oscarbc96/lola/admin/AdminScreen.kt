package io.github.oscarbc96.lola.admin

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Phone
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.pairing.AdminPinScreen
import io.github.oscarbc96.lola.pairing.LinkDeviceScreen
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner
import kotlinx.coroutines.launch

/** The sections of the bottom bar, with the ids of their words. */
private enum class AdminSection(val label: String, val title: String, val icon: ImageVector) {
    ARTICLES("admin-nav-articles", "admin-nav-articles", Icons.AutoMirrored.Filled.List),
    MENU("admin-nav-menu", "admin-menu-title", Icons.Filled.DateRange),
    TABLES("tables-title", "tables-title", Icons.Filled.Home),
    STAFF("admin-nav-staff", "admin-nav-staff", Icons.Filled.Person),
    DEVICES("admin-nav-devices", "admin-nav-devices", Icons.Filled.Phone),
}

/** A screen over a section, without the bottom bar. */
private enum class Sub { LINK, WIFI, PIN }

/**
 * The start screen of administration. Its session ends on its own: the PIN is
 * asked over the screen, which keeps what was typed.
 */
@Composable
internal fun AdminScreen(
    repository: LolaRepository,
    connection: ConnectionView,
    onRoles: () -> Unit,
    onUnsaved: (Boolean) -> Unit,
) {
    val colors = LolaThemeTokens.colors
    val writes = remember { AdminWrites(repository::request, repository::act, repository::refusal) {
            repository.text("admin-pin-unsure")
        } }
    var section by rememberSaveable { mutableStateOf(AdminSection.ARTICLES) }
    var editing by rememberSaveable { mutableStateOf<Editing?>(null) }
    // What to do once the PIN is right; `null` while it is not asked.
    var afterPin by remember { mutableStateOf<(() -> Unit)?>(null) }
    var entering by remember { mutableStateOf(false) }
    val focus = LocalFocusManager.current
    var sub by rememberSaveable { mutableStateOf<Sub?>(null) }
    var unsaved by remember { mutableStateOf<String?>(null) }
    var confirm by remember { mutableStateOf<Confirm?>(null) }
    var grid by remember { mutableStateOf<Grid?>(null) }
    val scope = rememberCoroutineScope()
    val leaveTitle = repository.text("admin-leave-title")
    val leaveYes = repository.text("admin-leave-yes")
    val host = remember {
        AdminHost(
            confirm = {
                focus.clearFocus()
                confirm = it
            },
            grid = {
                focus.clearFocus()
                grid = it
            },
            unsaved = { unsaved = it },
            leave = { text, go ->
                focus.clearFocus()
                val leave = {
                    unsaved = null
                    go()
                }
                if (text == null) {
                    leave()
                } else {
                    confirm = Confirm(leaveTitle, text, leaveYes, danger = true, run = leave)
                }
            },
        )
    }
    val dirty = editing?.let { it.draft != it.original } == true || unsaved != null
    SideEffect { onUnsaved(dirty) }
    val askPin = { then: () -> Unit ->
        focus.clearFocus()
        afterPin = then
    }
    LaunchedEffect(Unit) {
        if (writes.write() == Written.NeedsPin) {
            entering = true
            askPin {}
        }
    }
    // Asked again when what was waiting has gone and when a screen closes.
    var noPin by rememberSaveable { mutableStateOf(false) }
    val idle = connection.link == LinkState.ONLINE && connection.sending == 0u
    LaunchedEffect(idle, sub) {
        if (idle) writes.lacksPin()?.let { noPin = it }
    }
    Box(Modifier.fillMaxSize()) {
        val open = editing
        if (open != null) {
            ArticleEditor(
                repository,
                connection,
                writes,
                open,
                onChange = { editing = open.copy(draft = it) },
                onClose = { editing = null },
                askPin = askPin,
            )
        } else {
            Scaffold(
                bottomBar = {
                    if (sub != null) return@Scaffold
                    NavigationBar {
                        AdminSection.entries.forEach {
                            NavigationBarItem(
                                selected = it == section,
                                onClick = { if (it != section) host.leave(unsaved) { section = it } },
                                icon = { Icon(it.icon, contentDescription = null) },
                                label = { Text(repository.text(it.label), maxLines = 1) },
                                modifier = Modifier.testTag("admin-nav-${it.name}"),
                                colors = NavigationBarItemDefaults.colors(
                                    selectedIconColor = colors.onPrimary,
                                    selectedTextColor = colors.ink,
                                    indicatorColor = colors.primary,
                                ),
                            )
                        }
                    }
                },
            ) { padding ->
                Column(Modifier.fillMaxSize().padding(padding).consumeWindowInsets(padding)) {
                    val saver = key(section, sub) { rememberSaver(writes, askPin) }
                    when (sub) {
                        Sub.LINK -> {
                            BackHandler { sub = null }
                            LinkDeviceScreen(repository, connection, onBack = { sub = null })
                        }
                        Sub.WIFI -> WifiScreen(repository, saver, host, onClose = { sub = null })
                        Sub.PIN -> AdminPinForm(repository, saver, host, onClose = { sub = null })
                        null -> {
                            BackHandler(enabled = unsaved != null) { host.leave(unsaved, onRoles) }
                            Header(repository, repository.text(section.title)) { host.leave(unsaved, onRoles) }
                            connection.banner?.let { ConnectionBanner(it, Modifier.padding(horizontal = 16.dp)) }
                            if (noPin) {
                                NoAdminPinCard(
                                    repository,
                                    { host.leave(unsaved) { sub = Sub.PIN } },
                                    Modifier.padding(horizontal = 16.dp),
                                )
                            }
                            // Changes the server said no to after they were sent.
                            connection.problems.firstOrNull { it.table == null }?.let { refused ->
                                Column(Modifier.padding(horizontal = 16.dp)) {
                                    ConnectionBanner(repository.text("admin-not-saved"))
                                    Pill(
                                        repository.text("admin-understood"),
                                        { scope.launch { repository.act(Action.Dismiss(refused.command)) } },
                                    )
                                }
                            }
                            when (section) {
                                AdminSection.ARTICLES ->
                                    CartaScreen(repository, onOpen = { editing = it })
                                AdminSection.MENU -> MenuSection(repository, saver, host)
                                AdminSection.TABLES -> TablesSection(repository, saver, host)
                                AdminSection.STAFF -> StaffSection(repository, saver, host)
                                AdminSection.DEVICES -> DevicesSection(
                                    repository,
                                    connection,
                                    saver,
                                    host,
                                    onLink = { sub = Sub.LINK },
                                    onWifi = { sub = Sub.WIFI },
                                    onPin = { sub = Sub.PIN },
                                )
                            }
                        }
                    }
                }
            }
        }
        grid?.let { open ->
            AllergenSheet(
                repository,
                open.name,
                open.start,
                open.held,
                onClose = { grid = null },
                onDone = {
                    grid = null
                    open.done(it)
                },
            )
        }
        confirm?.let { ConfirmDialog(it, repository.text("admin-cancel")) { confirm = null } }
        afterPin?.let { then ->
            AdminPinScreen(
                repository,
                { pin -> repository.ask(Action.ChangeRole(Role.ADMIN, pin)) },
                onBack = {
                    afterPin = null
                    // Without a session there is nothing to show.
                    if (entering) onRoles()
                },
                onOpen = {
                    afterPin = null
                    entering = false
                    then()
                },
            )
        }
    }
}

@Composable
private fun Header(repository: LolaRepository, title: String, onRoles: () -> Unit) {
    val change = repository.text("role-title")
    Row(
        Modifier.heightIn(min = 64.dp).padding(start = 16.dp, end = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            Modifier.weight(1f).semantics { heading() },
            fontSize = 28.sp,
            fontWeight = FontWeight.Bold,
        )
        Pill(
            repository.text("nav-role"),
            onRoles,
            Modifier.testTag("open-roles").semantics { contentDescription = change },
            icon = Icons.Filled.Refresh,
        )
    }
}
