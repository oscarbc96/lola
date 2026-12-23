package io.github.oscarbc96.lola

/** What the start screen knows about the Rust core. */
internal sealed interface CoreStatus {
    data object Loading : CoreStatus

    data class Ready(val version: String) : CoreStatus

    data object Failed : CoreStatus
}

internal fun CoreStatus.label(): String = when (this) {
    CoreStatus.Loading -> "Loading core..."
    is CoreStatus.Ready -> "Core $version"
    CoreStatus.Failed -> "Core unavailable"
}

/** Runs [version], which loads the native library; any failure is [CoreStatus.Failed]. */
internal fun loadCoreStatus(version: () -> String): CoreStatus = try {
    CoreStatus.Ready(version())
} catch (e: Exception) {
    CoreStatus.Failed
} catch (e: LinkageError) {
    CoreStatus.Failed
}
