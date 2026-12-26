package io.github.oscarbc96.lola.admin

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.Device
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.pairing.nameId
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** The linked devices, the way to link another, the wifi, the administration PIN and the backup. */
@Composable
internal fun DevicesSection(
    repository: LolaRepository,
    connection: ConnectionView,
    saver: Saver,
    host: AdminHost,
    onLink: () -> Unit,
    onWifi: () -> Unit,
    onPin: () -> Unit,
) {
    val devices by repository.adminDevices.collectAsState()
    val session by repository.session.collectAsState()
    val own by produceState<String?>(null) { value = withContext(Dispatchers.IO) { repository.deviceId() } }
    val online = connection.link == LinkState.ONLINE
    // Asking for the backup asks for the list of devices first.
    LaunchedEffect(online) {
        if (online) saver.write(listOf(Action.BackupStatus))
    }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        saver.problem?.let { ConnectionBanner(it) }
        Pill(
            repository.text("admin-link-device"),
            onLink,
            Modifier.fillMaxWidth().testTag("link-device"),
            color = LolaThemeTokens.colors.primary,
            content = LolaThemeTokens.colors.onPrimary,
            icon = Icons.Filled.Add,
        )
        Pill(
            repository.text("admin-wifi"),
            onWifi,
            Modifier.fillMaxWidth().testTag("admin-wifi"),
            icon = Icons.Filled.Settings,
            detail = session?.wifi,
        )
        Pill(
            repository.text("admin-pin-title"),
            onPin,
            Modifier.fillMaxWidth().testTag("admin-pin"),
            icon = Icons.Filled.Lock,
        )
        session?.backup?.let { backup ->
            Card(Modifier.testTag("backup-card")) {
                Text(repository.text("admin-backup"), fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text(
                    backup.lastOk?.let { repository.text("admin-backup-last", "when" to repository.ago(it)) }
                        ?: repository.text("admin-backup-never"),
                )
                backup.failedAt?.let {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Icon(
                            Icons.Filled.Warning,
                            contentDescription = null,
                            tint = LolaThemeTokens.colors.onDangerContainer,
                        )
                        Text(
                            repository.text("admin-backup-failed", "when" to repository.ago(it)),
                            color = LolaThemeTokens.colors.onDangerContainer,
                            fontWeight = FontWeight.Bold,
                        )
                    }
                }
            }
        }
        devices.orEmpty().forEach { DeviceCard(repository, it, it.device == own, saver, host) }
    }
}

@Composable
private fun DeviceCard(repository: LolaRepository, device: Device, own: Boolean, saver: Saver, host: AdminHost) {
    val unlink = repository.text("admin-unlink-label", "name" to device.name)
    val title = repository.text("admin-unlink-title", "name" to device.name)
    val text = repository.text("admin-unlink-text")
    val yes = repository.text("admin-unlink")
    Card {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(device.name, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Text(repository.text(device.role.nameId))
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Icon(if (device.connected) Icons.Filled.Check else Icons.Filled.Close, contentDescription = null)
                    val seen = device.lastSeen.takeUnless { device.connected }
                    Text(
                        when {
                            device.connected -> repository.text("admin-device-connected")
                            seen != null -> repository.text("admin-device-seen", "ago" to repository.ago(seen))
                            else -> repository.text("admin-device-away")
                        },
                    )
                }
                device.clockDrift?.let {
                    val minutes = (kotlin.math.abs(it) / 60_000).coerceAtLeast(1).toString()
                    Text(
                        repository.text("admin-device-clock", "count" to minutes),
                        color = LolaThemeTokens.colors.onDangerContainer,
                    )
                }
                if (own) Text(repository.text("admin-device-this"), fontWeight = FontWeight.Bold)
            }
            // This one would lock itself out.
            if (!own) {
                IconButton(
                    onClick = {
                        host.confirm(
                            Confirm(title, text, yes, danger = true) {
                                saver.write(listOf(Action.UnlinkDevice(device.device), Action.ListDevices))
                            },
                        )
                    },
                    modifier = Modifier.testTag("unlink-${device.name}"),
                    enabled = !saver.busy,
                ) {
                    Icon(Icons.Filled.Delete, unlink)
                }
            }
        }
    }
}

/** The wifi the QR carries. Only its name comes back, and what is typed is not saved away. */
@Composable
internal fun WifiScreen(repository: LolaRepository, saver: Saver, host: AdminHost, onClose: () -> Unit) {
    val session by repository.session.collectAsState()
    val saved = session?.wifi
    var typed by rememberSaveable { mutableStateOf<String?>(null) }
    var password by remember { mutableStateOf("") }
    var open by rememberSaveable { mutableStateOf(false) }
    val name = typed ?: saved.orEmpty()
    val dirty = name != saved.orEmpty() || password.isNotEmpty() || open
    // Nothing typed keeps the stored password; a new wifi needs one, or to be open.
    val secret = if (open) "" else password.ifEmpty { null }
    val title = repository.text("admin-wifi")
    val leaveText = repository.text("admin-leave-text", "name" to title)
    SideEffect { host.unsaved(leaveText.takeIf { dirty }) }
    val leave = { host.leave(leaveText.takeIf { dirty }, onClose) }
    BackHandler(onBack = leave)
    val address by produceState("") { value = repository.server()?.address.orEmpty() }
    Column(
        Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BackTitle(repository, title, leave)
        saver.problem?.let { ConnectionBanner(it) }
        Text(repository.text("admin-wifi-help"))
        Field(repository.text("admin-wifi-name"), name, { typed = it }, Modifier.testTag("wifi-name"))
        Field(
            repository.text("wifi-password"),
            password,
            { password = it },
            Modifier.testTag("wifi-password"),
            hint = repository.text("admin-wifi-saved").takeIf { saved != null },
            transformation = PasswordVisualTransformation(),
        )
        Row(
            Modifier.fillMaxWidth()
                .toggleable(open, role = Role.Checkbox) { open = it }
                .testTag("wifi-open"),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Checkbox(open, onCheckedChange = null)
            Text(repository.text("admin-wifi-open"))
        }
        Card {
            Text(repository.text("admin-wifi-server"))
            Text(address, fontSize = 19.sp, fontWeight = FontWeight.Bold)
            Text(repository.text("admin-wifi-detected"))
        }
        Pill(
            repository.text("admin-save"),
            {
                saver.write(listOf(Action.SetWifi(name.trim(), secret), Action.ListDevices)) {
                    host.unsaved(null)
                    onClose()
                }
            },
            Modifier.fillMaxWidth().testTag("wifi-save"),
            color = LolaThemeTokens.colors.primary,
            content = LolaThemeTokens.colors.onPrimary,
            enabled = name.isNotBlank() && dirty && (saved != null || secret != null) && !saver.busy,
        )
    }
}

@Composable
internal fun BackTitle(repository: LolaRepository, title: String, onBack: () -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        IconButton(onClick = onBack, Modifier.testTag("back")) {
            Icon(Icons.AutoMirrored.Filled.ArrowBack, repository.text("back"))
        }
        Text(title, Modifier.semantics { heading() }, fontSize = 28.sp, fontWeight = FontWeight.Bold)
    }
}
