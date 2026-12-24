package io.github.oscarbc96.lola

import android.app.Application
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.network.HouseNetwork
import io.github.oscarbc96.lola.security.AesGcmCipher
import io.github.oscarbc96.lola.security.KeystoreKeychain
import io.github.oscarbc96.lola.security.KeystoreVault
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.async

/** What lives as long as the process. */
internal class Opened(val repository: LolaRepository, val network: HouseNetwork)

class LolaApplication : Application() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    /**
     * The core, one per process and closed with it: two would fight over the
     * same files. Loading the native library and opening stay off the main thread.
     */
    internal val opened: Deferred<Result<Opened>> by lazy {
        scope.async(Dispatchers.IO) {
            runCatching {
                val keychain = KeystoreKeychain(File(filesDir, "keys"), AesGcmCipher.androidKeystore())
                val core = LolaCore.withVault(
                    filesDir.absolutePath,
                    KeystoreVault(keychain),
                    packageManager.getPackageInfo(packageName, 0).versionName.orEmpty(),
                )
                val repository = LolaRepository(core, scope)
                Opened(repository, HouseNetwork(this@LolaApplication, repository, scope).apply { start() })
            }
        }
    }
}
