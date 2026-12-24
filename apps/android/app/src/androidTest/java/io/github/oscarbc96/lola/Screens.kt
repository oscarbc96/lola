package io.github.oscarbc96.lola

import android.graphics.Bitmap
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File

internal const val TABLES = 35

/** Long enough for a slow emulator: a passing test never waits this. */
private const val PATIENCE = 120_000L

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.waitForTag(tag: String) = waitUntilAtLeastOneExists(hasTestTag(tag), PATIENCE)

@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.waitForTables() = waitUntilNodeCount(hasTestTag("table-tile"), TABLES, PATIENCE)

/** Saves what is on the screen; CI collects `files/screenshots`. */
internal fun ComposeTestRule.screenshot(name: String) {
    waitForIdle()
    val instrumentation = InstrumentationRegistry.getInstrumentation()
    val folder = File(instrumentation.targetContext.filesDir, "screenshots").apply { mkdirs() }
    val bitmap = instrumentation.uiAutomation.takeScreenshot()
    File(folder, "$name.png").outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
}
