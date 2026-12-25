package io.github.oscarbc96.lola.admin

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.focus.FocusManager
import androidx.compose.ui.platform.LocalFocusManager
import io.github.oscarbc96.lola.core.Action
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

/** One change of a section at a time; the PIN is asked and the same change goes on. */
internal class Saver(
    private val writes: AdminWrites,
    private val scope: CoroutineScope,
    private val focus: FocusManager,
    private val askPin: (() -> Unit) -> Unit,
) {
    var busy by mutableStateOf(false)
        private set
    var problem by mutableStateOf<String?>(null)
        private set

    fun write(actions: List<Action>, done: () -> Unit = {}) {
        if (busy) return
        busy = true
        focus.clearFocus()
        scope.launch {
            try {
                when (val written = writes.write(*actions.toTypedArray())) {
                    Written.Done -> {
                        problem = null
                        done()
                    }
                    Written.NeedsPin -> askPin { write(actions, done) }
                    is Written.No -> problem = written.message
                }
            } finally {
                busy = false
            }
        }
    }
}

@Composable
internal fun rememberSaver(writes: AdminWrites, askPin: (() -> Unit) -> Unit): Saver {
    val scope = rememberCoroutineScope()
    val focus = LocalFocusManager.current
    return remember { Saver(writes, scope, focus, askPin) }
}
