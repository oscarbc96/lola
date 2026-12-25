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
import java.io.File

internal const val TABLES = 36

/** Long enough for a slow emulator: a passing test never waits this. */
internal const val PATIENCE = 120_000L

/** What never came leaves a picture of what was there instead. */
@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.waitForTag(tag: String) = try {
    waitUntilAtLeastOneExists(hasTestTag(tag), PATIENCE)
} catch (e: ComposeTimeoutException) {
    screenshot("failed-$tag")
    throw e
}

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.waitForTables() = waitUntilNodeCount(hasTestTag("table-tile"), TABLES, PATIENCE)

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
