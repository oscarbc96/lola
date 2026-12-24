package io.github.oscarbc96.lola

import android.Manifest
import android.os.Build
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.core.LolaCore
import java.io.File
import java.util.Locale
import kotlinx.coroutines.runBlocking

/** What `demo_house` invents, and the steps the tests of every screen share. */
internal object DemoHouse {
    const val ADDRESS = "10.0.2.2:7420"
    const val WAITER_PIN = "111213"
    const val ADMIN_PIN = "141516"

    fun argument(name: String): String =
        requireNotNull(InstrumentationRegistry.getArguments().getString(name)) { "pass -e $name" }

    val repository: LolaRepository
        get() {
            val app = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext
            return runBlocking { (app as LolaApplication).opened.await().getOrThrow().repository }
        }

    /** Before the activity starts: no system dialog covers it, and texts are in the longest language. */
    fun prepare(locale: String = "ca") {
        Locale.setDefault(Locale.forLanguageTag(locale))
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val name = instrumentation.targetContext.packageName
        val permissions = buildList {
            add(Manifest.permission.CAMERA)
            if (Build.VERSION.SDK_INT >= 33) add(Manifest.permission.POST_NOTIFICATIONS)
        }
        permissions.forEach { instrumentation.uiAutomation.grantRuntimePermission(name, it) }
    }

    /** Another device of the house in this process, linked to the bar by [PairAndSeeTablesTest]. */
    fun bar(): LolaCore {
        val files = InstrumentationRegistry.getInstrumentation().targetContext.filesDir
        return LolaCore(File(files, "demo-bar").absolutePath)
    }
}

internal fun ComposeTestRule.tap(tag: String) {
    waitForTag(tag)
    val node = onAllNodesWithTag(tag).onFirst()
    // A small screen scrolls; a node outside a scroll is always in view.
    try {
        node.performScrollTo()
    } catch (_: AssertionError) {
        // Nothing to scroll.
    }
    node.performClick()
}

internal fun ComposeTestRule.typeKeys(digits: String) = digits.forEach { tap("key-$it") }

/** From the first screen to the start screen of the role of the code. */
internal fun ComposeTestRule.pairByCode(code: String) {
    tap("pair-type")
    waitForTag("pair-address")
    onNodeWithTag("pair-address").performTextInput(DemoHouse.ADDRESS)
    typeKeys(code)
    waitForTag("pair-ready")
    onNodeWithTag("pair-start").assertIsEnabled()
}

/** From the "who are you" screen to the tables. */
internal fun ComposeTestRule.startShift() {
    waitForTag("staff-name")
    onAllNodesWithTag("staff-name").onFirst().performScrollTo().performClick()
    typeKeys(DemoHouse.WAITER_PIN)
    tap("pin-enter")
    waitForTables()
}
