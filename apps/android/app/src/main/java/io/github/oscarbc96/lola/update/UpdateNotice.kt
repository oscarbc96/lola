package io.github.oscarbc96.lola.update

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.StartActivityForResult
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.FileProvider
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.UpdateDownload
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import java.io.File
import kotlinx.coroutines.launch

/**
 * [content] with, below it and never over it, the notice of a newer app. With
 * `shown` off, as while an order is taken, nothing is shown nor opened.
 */
@Composable
internal fun WithUpdate(
    repository: LolaRepository,
    connection: ConnectionView,
    shown: Boolean = true,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val visible = shown && connection.update != null
    val visibleNow by rememberUpdatedState(visible)
    var downloading by remember { mutableStateOf(false) }
    var failure by remember { mutableStateOf<String?>(null) }
    // Downloaded and waiting for the permission to install.
    var waiting by rememberSaveable { mutableStateOf<String?>(null) }
    fun installOrAsk(path: String) {
        if (context.packageManager.canRequestPackageInstalls()) {
            waiting = null
            context.install(File(path))
        } else {
            waiting = path
        }
    }
    val settings = rememberLauncherForActivityResult(StartActivityForResult()) {
        waiting?.let(::installOrAsk)
    }
    fun download() {
        downloading = true
        failure = null
        scope.launch {
            when (val result = repository.downloadUpdate()) {
                // An order opened meanwhile is not interrupted: the notice stays.
                is UpdateDownload.Ready -> if (visibleNow) installOrAsk(result.path)
                is UpdateDownload.Failed -> failure = result.message
            }
            downloading = false
        }
    }

    Column(Modifier.fillMaxSize()) {
        // The notice takes the edge of the system, so the screen must not too.
        val inset = if (visible) Modifier.consumeWindowInsets(WindowInsets.navigationBars) else Modifier
        Box(Modifier.weight(1f).then(inset)) { content() }
        if (!visible) return@Column
        Surface(
            Modifier.fillMaxWidth().testTag("update-notice"),
            color = LolaThemeTokens.colors.surface,
            contentColor = LolaThemeTokens.colors.ink,
        ) {
            Column(Modifier.navigationBarsPadding().padding(horizontal = 12.dp, vertical = 4.dp)) {
                if (waiting != null) {
                    Text(
                        repository.text("update-permission"),
                        Modifier.padding(top = 8.dp).testTag("update-permission"),
                        fontSize = 15.sp,
                    )
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                        TextButton({ waiting = null }, Modifier.testTag("update-later")) {
                            Text(repository.text("update-later"))
                        }
                        TextButton({ settings.launch(context.installSettings()) }) {
                            Text(repository.text("update-permission-open"))
                        }
                    }
                } else {
                    failure?.let { Text(it, Modifier.padding(top = 8.dp), fontSize = 15.sp) }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(repository.text("update-notice"), Modifier.weight(1f), fontSize = 15.sp)
                        TextButton(::download, Modifier.testTag("update-install"), enabled = !downloading) {
                            Text(repository.text(if (downloading) "update-downloading" else "update-install"))
                        }
                    }
                }
            }
        }
    }
}

/** Where the user lets this app install others. */
private fun Context.installSettings() =
    Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))

/** The system installer, which asks to confirm. */
private fun Context.install(apk: File) {
    val uri = FileProvider.getUriForFile(this, "$packageName.files", apk)
    startActivity(
        Intent(Intent.ACTION_VIEW)
            .setDataAndType(uri, "application/vnd.android.package-archive")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),
    )
}
