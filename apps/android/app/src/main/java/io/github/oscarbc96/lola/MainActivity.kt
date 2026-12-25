package io.github.oscarbc96.lola

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import io.github.oscarbc96.lola.core.catalogText
import io.github.oscarbc96.lola.pairing.PairViewModel
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaTheme
import java.util.Locale
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        drawToTheEdges()
        val app = application as LolaApplication
        setContent {
            LolaTheme {
                val loaded by produceState<Result<Opened>?>(null) {
                    value = app.opened.await().onSuccess { it.repository.useLocale() }
                }
                val result = loaded
                val opened = result?.getOrNull()
                when {
                    result == null -> StartScreen { Loading() }
                    opened == null -> StartScreen { StartFailed() }
                    else -> LolaNav(opened.repository, opened.network.gate, pairing(opened))
                }
            }
        }
    }

    /** The permission of the local network may have gone while the app was away. */
    override fun onResume() {
        super.onResume()
        lifecycleScope.launch {
            (application as LolaApplication).opened.await().onSuccess { it.network.gate.check() }
        }
    }

    private fun pairing(opened: Opened): PairViewModel = ViewModelProvider(
        this,
        viewModelFactory { initializer { PairViewModel(opened.repository, opened.network) } },
    )[PairViewModel::class.java]
}

/**
 * The one place for the edges: the screen draws under the system bars, and the
 * system lays nothing of its own over the bottom one.
 */
internal fun ComponentActivity.drawToTheEdges(bars: SystemBarStyle? = null) {
    if (bars == null) enableEdgeToEdge() else enableEdgeToEdge(bars, bars)
    window.isNavigationBarContrastEnforced = false
}

@Composable
private fun StartScreen(content: @Composable () -> Unit) {
    Scaffold { padding ->
        Box(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) { content() }
    }
}

/** Shown while the core opens. */
@Composable
internal fun Loading() {
    // The words load the native library: the sign turns meanwhile, off the main thread.
    val words by produceState<String?>(null) {
        value = withContext(Dispatchers.IO) { startText("app-loading") }
    }
    CircularProgressIndicator(
        Modifier.testTag("loading").semantics { words?.let { contentDescription = it } },
    )
}

/** Words needed before the core is open; `null` without the native library. */
private fun startText(id: String): String? = try {
    catalogText(id, Locale.getDefault().toLanguageTag())
} catch (_: LinkageError) {
    null
}

/** The words need the native library: without it, a sign says it alone. */
@Composable
private fun StartFailed() {
    val words = remember { startText("start-failed") }
    if (words == null) {
        Icon(Icons.Filled.Warning, contentDescription = null, Modifier.size(LolaMinTouchTarget))
    } else {
        Text(words, Modifier.padding(24.dp), textAlign = TextAlign.Center)
    }
}
