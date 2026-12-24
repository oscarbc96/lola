package io.github.oscarbc96.lola.network

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

/** Android 17 and later ask for it before an app can reach the local network. */
internal const val LOCAL_NETWORK_PERMISSION = "android.permission.ACCESS_LOCAL_NETWORK"
private const val FIRST_WITH_PERMISSION = 37

internal enum class LocalNetwork {
    GRANTED,

    /** Not asked for yet. */
    NEEDED,

    /** The person said no. */
    DENIED,

    /** It worked before and somebody, or the system, took it away. */
    REVOKED,
}

internal interface PermissionMemory {
    val granted: Boolean

    /** Outlives the process: Android ends the app when it takes a permission away. */
    var wasGranted: Boolean
}

/** Whether the app may reach the local network, and why not. */
internal class LocalNetworkGate(private val memory: PermissionMemory) {
    private val current = MutableStateFlow(LocalNetwork.NEEDED)
    val state: StateFlow<LocalNetwork> = current

    init {
        check()
    }

    /** Looks again: after a system dialog and each time the app comes to the front. */
    fun check() {
        current.value = when {
            memory.granted -> LocalNetwork.GRANTED.also { memory.wasGranted = true }
            memory.wasGranted -> LocalNetwork.REVOKED
            else -> current.value.takeIf { it == LocalNetwork.DENIED } ?: LocalNetwork.NEEDED
        }
    }

    /** The person closed the system dialog. */
    fun answered() {
        check()
        if (current.value == LocalNetwork.NEEDED) current.value = LocalNetwork.DENIED
    }
}

internal class SystemPermission(private val context: Context) : PermissionMemory {
    private val preferences = context.getSharedPreferences("network", Context.MODE_PRIVATE)

    override val granted: Boolean
        get() = Build.VERSION.SDK_INT < FIRST_WITH_PERMISSION ||
            context.checkSelfPermission(LOCAL_NETWORK_PERMISSION) == PackageManager.PERMISSION_GRANTED

    override var wasGranted: Boolean
        get() = preferences.getBoolean(WAS_GRANTED, false)
        set(value) = preferences.edit().putBoolean(WAS_GRANTED, value).apply()

    private companion object {
        const val WAS_GRANTED = "local-network-was-granted"
    }
}
