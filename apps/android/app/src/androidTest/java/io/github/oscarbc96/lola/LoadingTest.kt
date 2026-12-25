package io.github.oscarbc96.lola

import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Needs the app in Catalan. */
@RunWith(AndroidJUnit4::class)
class LoadingTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun theLoadingSignSaysWhatItIsInTheAppsLanguage() {
        compose.setContent { Loading() }
        compose.onNodeWithTag("loading").assertContentDescriptionEquals("Carregant\u2026")
    }
}
