package io.github.oscarbc96.lola

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasContentDescriptionExactly
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Needs the app in Catalan. */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class LoadingTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun theLoadingSignSaysWhatItIsInTheAppsLanguage() {
        compose.setContent { Loading() }
        // The words come a moment after the sign: they load off the main thread.
        val said = hasTestTag("loading") and hasContentDescriptionExactly("Carregant\u2026")
        compose.waitUntilAtLeastOneExists(said, 10_000)
    }
}
