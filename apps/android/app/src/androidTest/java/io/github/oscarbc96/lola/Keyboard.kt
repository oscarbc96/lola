package io.github.oscarbc96.lola

import android.app.Activity
import android.os.ParcelFileDescriptor
import android.os.SystemClock
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.Dp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.platform.app.InstrumentationRegistry

/**
 * With the keyboard out, the button is still over it, and no further than [snug]
 * from it when given: more means the space of the keyboard is left twice. The
 * run has it off: it is on for this.
 */
@OptIn(ExperimentalTestApi::class)
internal fun ComposeTestRule.withKeyboard(activity: Activity, field: String, button: String, snug: Dp? = null) {
    softKeyboard(true)
    try {
        staysAboveTheKeyboard(activity, field, button, snug)
    } finally {
        softKeyboard(false)
    }
}

private fun ComposeTestRule.softKeyboard(on: Boolean) {
    val wanted = if (on) "1" else "0"
    shell("settings put secure show_ime_with_hard_keyboard $wanted")
    waitUntil(10_000) { shell("settings get secure show_ime_with_hard_keyboard").trim() == wanted }
    // A system dialog, such as of a launcher that stopped answering, keeps
    // the focus of the window, and a window without it gets no keyboard.
    if (on) shell("am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS")
}

private fun shell(command: String): String {
    val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
    // Read to its end: the command is over by then.
    return ParcelFileDescriptor.AutoCloseInputStream(automation.executeShellCommand(command))
        .use { it.readBytes().decodeToString() }
}

@OptIn(ExperimentalTestApi::class)
private fun ComposeTestRule.staysAboveTheKeyboard(activity: Activity, field: String, button: String, snug: Dp?) {
    val window = activity.window
    val ime = WindowInsetsCompat.Type.ime()
    val keys = WindowCompat.getInsetsController(window, window.decorView)
    fun insets() = requireNotNull(ViewCompat.getRootWindowInsets(window.decorView))
    fun keyboard() = runOnUiThread { insets().getInsets(ime).bottom }
    // The handle of the cursor is a second root.
    fun height() = onAllNodes(isRoot()).onFirst().fetchSemanticsNode().size.height
    // The hide can land late, over the next keyboard: waited until it stays away.
    fun leave() {
        runOnUiThread {
            activity.currentFocus?.clearFocus()
            keys.hide(ime)
        }
        var gone = 0L
        waitUntil(30_000) {
            val now = SystemClock.uptimeMillis()
            if (keyboard() > 0) gone = 0L else if (gone == 0L) gone = now
            gone != 0L && now - gone >= 1_000
        }
    }
    fun ask() {
        onNodeWithTag(field).performClick()
        runOnUiThread { keys.show(ime) }
    }
    waitForTag(field)
    runCatching { waitUntil(10_000) { activity.hasWindowFocus() } }
    // The emulator can drop a request for its keyboard: asked again.
    var asked = 0
    do {
        if (asked > 0) leave()
        ask()
        val out = runCatching { waitUntil(10_000) { keyboard() > 0 } }.isSuccess
    } while (!out && ++asked < 3)
    var covered = keyboard()
    val shown = covered > 0
    if (!shown) {
        // An image that shows none: the app is told of one, and its layout still checked.
        covered = height() / 3
        runOnUiThread {
            val given = WindowInsetsCompat.Builder(insets())
                .setInsets(ime, Insets.of(0, 0, 0, covered))
                .setVisible(ime, true)
                .build()
            ViewCompat.dispatchApplyWindowInsets(window.decorView, given)
        }
    }
    // A keyboard that is out can still settle at another height, or leave: read it each time.
    fun over() = if (shown) keyboard() else covered
    fun bottom() = onNodeWithTag(button).fetchSemanticsNode().boundsInRoot.bottom
    fun waitToFit() = runCatching {
        waitUntil(10_000) { over().let { it > 0 && bottom() <= height() - it } }
    }
    var fits = waitToFit()
    var again = 0
    while (fits.isFailure && over() == 0 && again++ < 3) {
        ask()
        fits = waitToFit()
    }
    fits.exceptionOrNull()?.let {
        screenshot("failed-$button-keyboard")
        throw AssertionError(
            "$button over the keyboard: bottom ${bottom()}, root ${height()}, keyboard ${over()}",
            it,
        )
    }
    snug?.let {
        val gap = height() - over() - bottom()
        check(gap <= it.value * activity.resources.displayMetrics.density) { "$button $gap px over the keyboard" }
    }
    leave()
    if (!shown) {
        runOnUiThread { ViewCompat.dispatchApplyWindowInsets(window.decorView, insets()) }
    }
}
