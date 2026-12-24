package io.github.oscarbc96.lola.security

import io.github.oscarbc96.lola.core.KeyVault
import io.github.oscarbc96.lola.core.VaultException

private const val DEVICE_KEY = "lola:device-key"

/** The key of this device, sealed with one that never leaves the Android Keystore. */
internal class KeystoreVault(private val keychain: PlatformKeychain) : KeyVault {
    override fun save(key: String) = guarded {
        keychain.write(DEVICE_KEY, "device", key.toByteArray(Charsets.UTF_8))
    }

    override fun load(): String? = guarded {
        keychain.read(DEVICE_KEY)?.secret?.toString(Charsets.UTF_8)
    }

    private inline fun <T> guarded(block: () -> T): T = try {
        block()
    } catch (_: KeychainFailure) {
        throw VaultException.Failed()
    }
}
