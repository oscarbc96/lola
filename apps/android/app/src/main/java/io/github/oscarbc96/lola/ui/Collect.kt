package io.github.oscarbc96.lola.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.StateFlow

/**
 * Collects on the main thread. The test rule would otherwise go on, and recompose,
 * on the background thread that emitted.
 */
@Composable
fun <T> StateFlow<T>.collectOnMain(): State<T> = collectAsState(Dispatchers.Main.immediate)
