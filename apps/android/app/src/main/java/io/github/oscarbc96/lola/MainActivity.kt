package io.github.oscarbc96.lola

import android.os.Bundle
import androidx.activity.ComponentActivity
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
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import io.github.oscarbc96.lola.theme.LolaTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val app = application as LolaApplication
        setContent {
            LolaTheme {
                val opened by produceState<Result<LolaRepository>?>(null) {
                    value = app.repository.await().onSuccess { it.useLocale() }
                }
                val result = opened
                val repository = result?.getOrNull()
                when {
                    result == null -> StartScreen(CoreStatus.Loading)
                    repository == null -> StartScreen(CoreStatus.Failed)
                    else -> LolaNav(repository, pairing(repository))
                }
            }
        }
    }

    private fun pairing(repository: LolaRepository): PairViewModel = ViewModelProvider(
        this,
        viewModelFactory { initializer { PairViewModel(repository) } },
    )[PairViewModel::class.java]
}

@Composable
private fun StartScreen(status: CoreStatus) {
    Scaffold { padding ->
        Box(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
            Text(status.label())
        }
    }
}
