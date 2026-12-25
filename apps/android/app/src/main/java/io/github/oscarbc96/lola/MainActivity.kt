package io.github.oscarbc96.lola

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import io.github.oscarbc96.lola.pairing.PairViewModel
import io.github.oscarbc96.lola.theme.LolaTheme
import kotlinx.coroutines.launch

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
                    result == null -> StartScreen(CoreStatus.Loading)
                    opened == null -> StartScreen(CoreStatus.Failed)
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
private fun StartScreen(status: CoreStatus) {
    Scaffold { padding ->
        Box(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
            Text(status.label())
        }
    }
}
