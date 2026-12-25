package io.github.oscarbc96.lola.pairing

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.admin.BackTitle
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.PairingException
import io.github.oscarbc96.lola.core.PairingOffer
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner
import kotlinx.coroutines.delay

/** Small enough to see the code below it, big enough for the camera of an old phone. */
private val QR_SIDE = 240.dp

/** Administration shows the code that links another device. */
@Composable
internal fun LinkDeviceScreen(repository: LolaRepository, connection: ConnectionView, onBack: () -> Unit) {
    val session by repository.session.collectAsState()
    var role by rememberSaveable { mutableStateOf(Role.WAITER) }
    var round by rememberSaveable { mutableIntStateOf(0) }
    val offers = remember { LinkOfferController(repository::request) }
    val offer by offers.state.collectAsState()
    var askingPin by rememberSaveable { mutableStateOf(false) }
    val online = connection.link == LinkState.ONLINE
    LaunchedEffect(role, round, online) {
        if (online) offers.offer(role)
    }
    // A code that ran out is replaced. The wait has a floor for a device whose clock runs ahead.
    val expires = session?.pairing?.takeIf { it.role == role }?.expiresAt
    LaunchedEffect(expires) {
        if (expires != null) {
            delay((expires - System.currentTimeMillis()).coerceAtLeast(30_000))
            round++
        }
    }
    if (askingPin) {
        AdminPinScreen(
            repository,
            offers::openAdministration,
            onBack = { askingPin = false },
            onOpen = {
                askingPin = false
                round++
            },
        )
        return
    }
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        BackTitle(repository, repository.text("link-title"), onBack)
        connection.banner?.let { ConnectionBanner(it) }
        RolePicker(repository, role) { role = it }
        offer.problem?.let { Problem(it) }
        if (offer.needsPin) {
            BigButton(
                repository.text("admin-pin-title"),
                { askingPin = true },
                Modifier.testTag("link-pin"),
                enabled = online,
            )
        }
        session?.pairing?.takeIf { online && it.role == role }?.let { Offer(repository, it) }
        BigButton(repository.text("link-new"), { round++ }, enabled = online, quiet = true)
    }
}

/** What the new device will do: a list that drops down. */
@Composable
private fun RolePicker(repository: LolaRepository, role: Role, onPick: (Role) -> Unit) {
    var open by remember { mutableStateOf(false) }
    val colors = LolaThemeTokens.colors
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(repository.text("link-role"), fontSize = 15.sp, fontWeight = FontWeight.Bold)
        Box {
            Surface(
                onClick = { open = true },
                modifier = Modifier.fillMaxWidth().testTag("link-role"),
                shape = RoundedCornerShape(8.dp),
                color = colors.surface,
                contentColor = colors.ink,
                border = BorderStroke(1.dp, colors.onDisabled),
            ) {
                Row(
                    Modifier.heightIn(min = 52.dp).padding(horizontal = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        repository.text(role.nameId),
                        Modifier.weight(1f),
                        fontSize = 17.sp,
                        fontWeight = FontWeight.SemiBold,
                    )
                    Icon(Icons.Filled.ArrowDropDown, contentDescription = null)
                }
            }
            DropdownMenu(open, onDismissRequest = { open = false }, containerColor = colors.surface) {
                Role.entries.forEach {
                    DropdownMenuItem(
                        text = { RoleName(repository, it) },
                        onClick = {
                            open = false
                            onPick(it)
                        },
                        modifier = Modifier.testTag("link-role-${it.name}"),
                    )
                }
            }
        }
    }
}

@Composable
private fun RoleName(repository: LolaRepository, role: Role) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(role.icon(), contentDescription = null, Modifier.size(22.dp))
        Text(repository.text(role.nameId), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
    }
}

@Composable
private fun Offer(repository: LolaRepository, offer: PairingOffer) {
    val scanned = remember(offer.qr) {
        try {
            repository.readQr(offer.qr)
        } catch (_: PairingException) {
            null
        }
    }
    Text(repository.text("link-help"), Modifier.testTag("link-code"), fontSize = 17.sp, lineHeight = 23.sp)
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        QrPicture(offer.qr, repository.text("link-title"))
    }
    Surface(
        Modifier.fillMaxWidth(),
        RoundedCornerShape(16.dp),
        LolaThemeTokens.colors.surface,
        LolaThemeTokens.colors.ink,
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(repository.text("link-no-camera"), fontSize = 20.sp, fontWeight = FontWeight.Bold)
            scanned?.wifiName?.takeIf { it.isNotBlank() }?.let { Fact(repository.text("setup-wifi"), it) }
            scanned?.let { Fact(repository.text("link-address"), it.server) }
            Fact(repository.text("pair-code"), offer.code.chunked(4).joinToString(" "), size = 30)
        }
    }
    Text(repository.text("link-warning"), Modifier.testTag("link-warning"), fontSize = 17.sp, lineHeight = 22.sp)
}

/** Black on white in both themes, with the margin a camera needs. */
@Composable
private fun QrPicture(text: String, label: String) {
    val modules = remember(text) { qrModules(text) }
    Surface(
        Modifier.semantics { contentDescription = label },
        RoundedCornerShape(20.dp),
        Color.White,
    ) {
        Canvas(Modifier.padding(14.dp).size(QR_SIDE)) {
            // Whole pixels: a seam between two squares confuses a camera.
            val side = (size.width / modules.size).toInt().toFloat()
            val margin = (size.width - side * modules.size) / 2
            repeat(modules.size) { y ->
                repeat(modules.size) { x ->
                    if (modules.dark(x, y)) {
                        drawRect(Color.Black, Offset(margin + x * side, margin + y * side), Size(side, side))
                    }
                }
            }
        }
    }
}
