package io.github.oscarbc96.lola.pairing

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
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
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.PairingException
import io.github.oscarbc96.lola.core.PairingOffer
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.theme.LolaThemeTokens

/** Administration shows the code that links another device. */
@Composable
internal fun LinkDeviceScreen(repository: LolaRepository, connection: ConnectionView, onRoles: () -> Unit) {
    val session by repository.session.collectAsState()
    var role by rememberSaveable { mutableStateOf(Role.WAITER) }
    var round by rememberSaveable { mutableIntStateOf(0) }
    var problem by remember { mutableStateOf<String?>(null) }
    val online = connection.link == LinkState.ONLINE
    LaunchedEffect(role, round, online) {
        if (online) problem = repository.ask(Action.CreatePairing(role))
    }
    LinkPage(repository.text("link-title"), help = null, banner = connection.banner) {
        SmallButton(repository.text("who-change-role"), onRoles, Modifier.testTag("open-roles"))
        Text(repository.text("link-role"), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
        Role.entries.chunked(2).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach { RoleChoice(repository, it, it == role, { role = it }, Modifier.weight(1f)) }
            }
        }
        problem?.let { Problem(it) }
        session?.pairing?.takeIf { online && it.role == role }?.let { Offer(repository, it) }
        BigButton(repository.text("link-new"), { round++ }, enabled = online, quiet = true)
    }
}

@Composable
private fun RoleChoice(
    repository: LolaRepository,
    role: Role,
    chosen: Boolean,
    onClick: () -> Unit,
    modifier: Modifier,
) {
    ChoiceCard(chosen, onClick, modifier.testTag("link-role-${role.name}")) {
        Row(
            Modifier.heightIn(min = 56.dp).padding(horizontal = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(role.icon(), contentDescription = null, Modifier.size(22.dp))
            Text(repository.text(role.nameId), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
        }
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
    QrPicture(offer.qr, repository.text("link-title"))
    Surface(
        Modifier.fillMaxWidth(),
        RoundedCornerShape(14.dp),
        LolaThemeTokens.colors.surface,
        LolaThemeTokens.colors.ink,
    ) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(repository.text("link-no-camera"), fontSize = 20.sp, fontWeight = FontWeight.Bold)
            scanned?.wifiName?.takeIf { it.isNotBlank() }?.let { Fact(repository.text("setup-wifi"), it) }
            scanned?.let { Fact(repository.text("pair-address"), it.server) }
            Fact(repository.text("pair-code"), offer.code.chunked(4).joinToString(" "))
        }
    }
    Text(repository.text("link-warning"), Modifier.testTag("link-warning"), fontSize = 16.sp, lineHeight = 22.sp)
}

/** Black on white in both themes, with the margin a camera needs. */
@Composable
private fun QrPicture(text: String, label: String) {
    val modules = remember(text) { qrModules(text) }
    Surface(
        Modifier.fillMaxWidth().aspectRatio(1f).semantics { contentDescription = label },
        RoundedCornerShape(20.dp),
        Color.White,
    ) {
        Canvas(Modifier.padding(28.dp).aspectRatio(1f)) {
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
