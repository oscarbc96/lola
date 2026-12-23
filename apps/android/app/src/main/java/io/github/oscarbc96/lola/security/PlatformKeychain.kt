package io.github.oscarbc96.lola.security

/** An account and its secret. */
internal class KeychainEntry(val account: String, val secret: ByteArray)

/** Why a keychain call failed; no detail ever carries a secret. */
internal sealed class KeychainFailure : Exception() {
    class Locked : KeychainFailure()

    class Denied : KeychainFailure()

    class Failed(val detail: String) : KeychainFailure()
}

/** Secrets by url: write is an upsert, deleting a missing entry is fine, a missing entry reads as null. */
internal interface PlatformKeychain {
    fun read(url: String): KeychainEntry?

    fun write(url: String, account: String, secret: ByteArray)

    fun delete(url: String)
}
