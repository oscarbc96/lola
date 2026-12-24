package io.github.oscarbc96.lola.pairing

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.LifecycleResumeEffect
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.network.LOCAL_NETWORK_PERMISSION
import io.github.oscarbc96.lola.network.SaveWifi
import io.github.oscarbc96.lola.network.WifiAnswer
import io.github.oscarbc96.lola.network.WifiKey
import io.github.oscarbc96.lola.network.canSuggestWifi
import io.github.oscarbc96.lola.theme.LolaDark
import io.github.oscarbc96.lola.theme.LolaThemeTokens

/** The codes of the server have this many digits. */
private const val CODE_LENGTH = 8

/** From a code to a device ready to work. */
@Composable
internal fun PairingScreen(repository: LolaRepository, pairing: PairViewModel, connection: ConnectionView) {
    val state by pairing.state.collectAsState()
    val problem = state.problem?.let { repository.text(it) }
    when (state.step) {
        PairingStep.SCAN -> ScanScreen(repository, pairing, connection.banner, problem)
        PairingStep.CODE -> CodeScreen(repository, pairing, problem)
        else -> SetupScreen(repository, pairing, connection, state.step, problem)
    }
}

@Composable
private fun ScanScreen(repository: LolaRepository, pairing: PairViewModel, banner: String?, problem: String?) {
    val context = LocalContext.current
    var allowed by remember { mutableStateOf(context.has(Manifest.permission.CAMERA)) }
    var asked by rememberSaveable { mutableStateOf(false) }
    val ask = rememberLauncherForActivityResult(RequestPermission()) { allowed = it }
    LaunchedEffect(Unit) {
        if (!allowed && !asked) {
            asked = true
            ask.launch(Manifest.permission.CAMERA)
        }
    }
    LifecycleResumeEffect(Unit) {
        allowed = context.has(Manifest.permission.CAMERA)
        onPauseOrDispose {}
    }
    LinkPage(repository.text("scan-title"), repository.text("scan-help"), Modifier.testTag("pair-scan"), banner) {
        val shape = RoundedCornerShape(16.dp)
        Box(
            Modifier
                .fillMaxWidth()
                .aspectRatio(1f)
                .clip(shape)
                .background(LolaDark.ground)
                .border(4.dp, LolaThemeTokens.colors.amber, shape),
            contentAlignment = Alignment.Center,
        ) {
            if (allowed) {
                QrCamera(pairing::scanned, Modifier.fillMaxSize().padding(4.dp))
            } else {
                Text(
                    repository.text("scan-camera"),
                    Modifier.padding(24.dp),
                    color = LolaDark.ink,
                    fontSize = 18.sp,
                    textAlign = TextAlign.Center,
                )
            }
        }
        problem?.let { Problem(it, Modifier.testTag("pair-problem")) }
        if (!allowed) BigButton(repository.text("permission-settings"), context::openAppSettings)
        BigButton(
            repository.text("scan-type"),
            pairing::typeInstead,
            Modifier.testTag("pair-type"),
            quiet = true,
        )
    }
}

@Composable
private fun CodeScreen(repository: LolaRepository, pairing: PairViewModel, problem: String?) {
    var address by rememberSaveable { mutableStateOf("") }
    var code by remember { mutableStateOf("") }
    val send = {
        if (code.length == CODE_LENGTH) pairing.typed(address, code)
    }
    BackHandler(onBack = pairing::scanInstead)
    LinkPage(repository.text("code-title"), repository.text("code-help")) {
        OutlinedTextField(
            value = address,
            onValueChange = { address = it },
            modifier = Modifier.fillMaxWidth().testTag("pair-address"),
            label = { Text(repository.text("pair-address")) },
            textStyle = TextStyle(fontSize = 22.sp),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(
                onDone = {
                    defaultKeyboardAction(ImeAction.Done)
                    send()
                },
            ),
            singleLine = true,
            shape = RoundedCornerShape(10.dp),
            colors = OutlinedTextFieldDefaults.colors(
                focusedContainerColor = LolaThemeTokens.colors.surface,
                unfocusedContainerColor = LolaThemeTokens.colors.surface,
                unfocusedBorderColor = LolaThemeTokens.colors.onDisabled,
            ),
        )
        Text(repository.text("pair-code"), fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
        DigitCells(code, CODE_LENGTH, Modifier.testTag("pair-code"))
        problem?.let { Problem(it, Modifier.testTag("pair-problem")) }
        Keypad(
            erase = repository.text("key-erase"),
            enabled = true,
            onDigit = {
                if (code.length < CODE_LENGTH) {
                    code += it
                    send()
                }
            },
            onErase = { code = code.dropLast(1) },
            back = BackKey(repository.text("back"), pairing::scanInstead),
        )
    }
}

@Composable
private fun SetupScreen(
    repository: LolaRepository,
    pairing: PairViewModel,
    connection: ConnectionView,
    step: PairingStep,
    problem: String?,
) {
    val linked = step == PairingStep.LINKED
    val ready = linked && connection.link == LinkState.ONLINE
    val server by produceState<String?>(null, linked) { value = repository.server()?.address }
    BackHandler(enabled = !linked, onBack = pairing::scanInstead)
    LinkPage(
        repository.text(if (ready) "setup-ready" else "setup-title"),
        help = null,
        Modifier.testTag(if (ready) "pair-ready" else "pair-setup"),
        banner = connection.banner.takeIf { linked && connection.link == LinkState.OFFLINE },
    ) {
        SetupRow(
            repository.text("setup-wifi"),
            pairing.wifi?.name ?: repository.text("setup-own-wifi"),
            done = step == PairingStep.LINKING || linked,
        )
        SetupRow(
            repository.text("setup-server"),
            server?.takeIf { linked } ?: repository.text("setup-server-detail"),
            done = linked,
        )
        SetupRow(repository.text("setup-data"), repository.text("setup-data-detail"), done = ready)
        SetupRow(
            repository.text("setup-role"),
            connection.role?.takeIf { linked }?.let { repository.text(it.nameId) }.orEmpty(),
            done = ready && connection.role != null,
        )
        when (step) {
            PairingStep.PERMISSION -> AskPermission(repository, problem, pairing::permissionAnswered)
            PairingStep.WIFI -> pairing.wifi?.let { JoinWifi(repository, it, problem, pairing::wifiAnswered) }
            else -> Unit
        }
        if (step == PairingStep.PERMISSION || step == PairingStep.WIFI) {
            BigButton(repository.text("back"), pairing::scanInstead, Modifier.testTag("back"), quiet = true)
        } else {
            BigButton(
                repository.text("setup-start"),
                pairing::start,
                Modifier.testTag("pair-start"),
                enabled = ready,
            )
        }
    }
}

@Composable
private fun SetupRow(name: String, detail: String, done: Boolean) {
    val colors = LolaThemeTokens.colors
    Surface(Modifier.fillMaxWidth(), RoundedCornerShape(14.dp), colors.surface, colors.ink) {
        Row(
            Modifier.heightIn(min = 76.dp).padding(horizontal = 16.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Surface(
                Modifier.size(40.dp),
                CircleShape,
                if (done) colors.primary else colors.surface,
                if (done) colors.onPrimary else colors.ink,
                border = BorderStroke(2.dp, if (done) colors.primary else colors.onDisabled),
            ) {
                if (done) Icon(Icons.Filled.Check, contentDescription = null, Modifier.padding(8.dp))
            }
            Column {
                Text(name, fontSize = 16.sp)
                if (detail.isNotEmpty()) Text(detail, fontSize = 20.sp, fontWeight = FontWeight.Bold)
            }
        }
    }
}

/** Why Android asks, before it asks. */
@Composable
internal fun AskPermission(repository: LolaRepository, problem: String?, onAnswer: () -> Unit) {
    val context = LocalContext.current
    val ask = rememberLauncherForActivityResult(RequestPermission()) { onAnswer() }
    LifecycleResumeEffect(Unit) {
        // Back from the settings.
        if (context.has(LOCAL_NETWORK_PERMISSION)) onAnswer()
        onPauseOrDispose {}
    }
    Text(repository.text("permission-help"), fontSize = 17.sp, lineHeight = 23.sp)
    problem?.let { Problem(it, Modifier.testTag("pair-problem")) }
    BigButton(
        repository.text("permission-button"),
        { ask.launch(LOCAL_NETWORK_PERMISSION) },
        Modifier.testTag("permission-button"),
    )
    // After two refusals Android does not ask any more.
    if (problem != null) {
        BigButton(repository.text("permission-settings"), context::openAppSettings, quiet = true)
    }
}

@Composable
private fun JoinWifi(
    repository: LolaRepository,
    wifi: WifiOffer,
    problem: String?,
    onAnswer: (WifiAnswer) -> Unit,
) {
    val context = LocalContext.current
    if (canSuggestWifi) {
        val save = rememberLauncherForActivityResult(SaveWifi(), onAnswer)
        val open = { save.launch(WifiKey(wifi.name, wifi.password)) }
        var asked by rememberSaveable { mutableStateOf(false) }
        LaunchedEffect(Unit) {
            if (!asked) {
                asked = true
                open()
            }
        }
        Text(repository.text("wifi-help"), fontSize = 17.sp, lineHeight = 23.sp)
        problem?.let { Problem(it, Modifier.testTag("pair-problem")) }
        BigButton(repository.text("wifi-join"), open)
    } else {
        Text(repository.text("wifi-typed-help"), fontSize = 17.sp, lineHeight = 23.sp)
        Fact(repository.text("setup-wifi"), wifi.name)
        Fact(repository.text("wifi-password"), wifi.password)
        BigButton(repository.text("wifi-open"), { context.startActivity(Intent(Settings.Panel.ACTION_WIFI)) })
    }
    if (!canSuggestWifi || problem != null) {
        BigButton(repository.text("wifi-joined"), { onAnswer(WifiAnswer.JOINED) }, quiet = true)
    }
}

/** A name and its value, big enough to copy by hand: below the name when both do not fit. */
@Composable
internal fun Fact(name: String, value: String, size: Int = 19) {
    FlowRow(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        itemVerticalAlignment = Alignment.CenterVertically,
    ) {
        Text(name, Modifier.padding(end = 12.dp), fontSize = 17.sp)
        Text(value, fontSize = size.sp, fontWeight = FontWeight.Bold)
    }
}

internal fun Context.has(permission: String): Boolean =
    checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

internal fun Context.openAppSettings() = startActivity(
    Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)),
)
