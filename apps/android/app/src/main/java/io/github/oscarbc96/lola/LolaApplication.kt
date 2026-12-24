package io.github.oscarbc96.lola

import android.app.Application
import io.github.oscarbc96.lola.core.LolaCore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async

class LolaApplication : Application() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    /**
     * The core, one per process and closed with it: two would fight over the
     * same files. Loading the native library and opening stay off the main thread.
     */
    val repository: Deferred<Result<LolaRepository>> by lazy {
        scope.async(Dispatchers.IO) {
            runCatching { LolaRepository(LolaCore(filesDir.absolutePath), scope) }
        }
    }
}
