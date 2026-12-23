package io.github.oscarbc96.lola

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.theme.LolaTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val dataDir = filesDir.absolutePath
        setContent {
            LolaTheme {
                // Loading the native library and opening the core stay off the main thread.
                val status by produceState<CoreStatus>(CoreStatus.Loading) {
                    value = withContext(Dispatchers.IO) {
                        loadCoreStatus { LolaCore(dataDir).use { it.appInfo().version } }
                    }
                }
                StartScreen(status)
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun StartScreen(status: CoreStatus) {
    Scaffold(topBar = { TopAppBar(title = { Text("Lola") }) }) { padding ->
        Box(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
            Text(status.label())
        }
    }
}
