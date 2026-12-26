package io.github.oscarbc96.lola

import android.graphics.Bitmap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.test.ComposeTimeoutException
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onRoot
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.core.LinkState
import java.io.File

internal const val TABLES = 36

/** Long enough for a slow emulator: a passing test never waits this. */
internal const val PATIENCE = 120_000L

/** What never comes leaves a picture of what was there instead. */
@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.waitForTag(tag: String) = orPicture(tag) {
    waitUntilAtLeastOneExists(hasTestTag(tag), PATIENCE)
}

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.waitForTables() = orPicture("tables") {
    waitUntilNodeCount(hasTestTag("table-tile"), TABLES, PATIENCE)
}

/** The tables come from the phone's own copy: they do not say that the server is there. */
internal fun ComposeTestRule.waitForServer() = orPicture("server") {
    waitUntil(PATIENCE) { DemoHouse.repository.connection.value?.link == LinkState.ONLINE }
}

private fun ComposeTestRule.orPicture(name: String, wait: () -> Unit) = try {
    wait()
} catch (e: ComposeTimeoutException) {
    screenshot("failed-$name")
    throw e
}

/**
 * Saves the app's window; CI collects `files/screenshots`. `captureToImage`
 * waits for a new frame, so the picture is never older than the checks before it.
 */
internal fun ComposeTestRule.screenshot(name: String) {
    waitForIdle()
    val instrumentation = InstrumentationRegistry.getInstrumentation()
    val folder = File(instrumentation.targetContext.filesDir, "screenshots").apply { mkdirs() }
    val bitmap = onRoot().captureToImage().asAndroidBitmap()
    File(folder, "$name.png").outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
}
