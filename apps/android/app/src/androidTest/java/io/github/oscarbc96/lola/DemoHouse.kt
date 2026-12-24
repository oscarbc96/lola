package io.github.oscarbc96.lola

import android.Manifest
import android.app.LocaleManager
import android.content.Context
import android.os.Build
import android.os.LocaleList
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.hasTextExactly
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.AnnotatedString
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.Release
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
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        speak(instrumentation.targetContext.applicationContext, locale)
        val name = instrumentation.targetContext.packageName
        val permissions = buildList {
            add(Manifest.permission.CAMERA)
            if (Build.VERSION.SDK_INT >= 33) add(Manifest.permission.POST_NOTIFICATIONS)
        }
        permissions.forEach { instrumentation.uiAutomation.grantRuntimePermission(name, it) }
    }

    /** The language of the app alone: the system tells the process a moment later. */
    private fun speak(app: Context, locale: String) {
        if (Build.VERSION.SDK_INT < 33) return Locale.setDefault(Locale.forLanguageTag(locale))
        app.getSystemService(LocaleManager::class.java).applicationLocales =
            LocaleList.forLanguageTags(locale)
        val end = System.currentTimeMillis() + 30_000
        while (app.resources.configuration.locales[0].language != locale) {
            check(System.currentTimeMillis() < end) { "the app does not speak $locale" }
            Thread.sleep(100)
        }
    }

    /** The demo house numbers what it invents. */
    fun id(n: Int) = "00000000-0000-0000-0000-%012x".format(n)

    /** By the waiter of the shift, with or without the server. */
    fun orderALemonade(table: Int) = runBlocking {
        val add = Action.DraftAdd(id(table), id(1), emptyList(), emptyList(), "")
        listOf(add, Action.SendDraft(id(table), Release.HOLD)).forEach {
            val result = repository.act(it)
            check(result !is ActResult.Refused) { "$result" }
        }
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
    // Without focus: the system keyboard coming and going moves the keys under a tap.
    onNodeWithTag("pair-address").performSemanticsAction(SemanticsActions.SetText) {
        it(AnnotatedString(DemoHouse.ADDRESS))
    }
    typeKeys(code.dropLast(1))
    val typed = hasAnyAncestor(hasTestTag("pair-code")) and !hasTextExactly("")
    onAllNodes(typed and hasText("", substring = true), useUnmergedTree = true).assertCountEquals(code.length - 1)
    typeKeys(code.takeLast(1))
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
