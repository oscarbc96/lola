package io.github.oscarbc96.lola

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.AnnotatedString
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Presence
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.BeforeClass
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val NAME = "Demo croquettes"

/** Runs after [PairAndSeeTablesTest]: a waiter with the shift on, and leaves it so. */
@RunWith(AndroidJUnit4::class)
class AdminCartaTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @OptIn(ExperimentalTestApi::class)
    @Test
    fun addsAnArticleWithComponentsThatOtherDevicesSee() {
        compose.waitForTables()
        compose.tap("who")
        compose.tap("open-roles")
        compose.tap("role-ADMIN")
        compose.typeKeys(DemoHouse.ADMIN_PIN)
        compose.tap("pin-enter")
        compose.waitForTag("article-row")
        // The demo house never reviewed its articles.
        compose.waitUntilAtLeastOneExists(hasText("Falten al·lèrgens", substring = true), 30_000)
        compose.screenshot("10-carta")

        compose.tap("article-new")
        type("article-name", NAME)
        type("article-price", "8,50")
        compose.tap("family-Picar")
        type("article-component", "ceba, tomàquet")
        compose.tap("component-add")
        compose.screenshot("11-new-article")
        compose.tap("article-allergens")
        compose.tap("allergen-GLUTEN")
        compose.tap("allergen-MILK")
        compose.tap("allergen-MILK")
        compose.screenshot("12-allergens")
        compose.tap("allergen-done")
        compose.tap("admin-back")
        compose.waitForTag("dialog-confirm")
        compose.screenshot("13-leave-without-saving")
        compose.tap("dialog-cancel")
        compose.screenshot("14-article")
        compose.tap("article-save")
        // The list is longer than the screen.
        type("article-search", "croquettes")
        compose.waitUntilAtLeastOneExists(hasText(NAME), 30_000)
        compose.screenshot("15-carta-saved")

        DemoHouse.bar().use { bar ->
            compose.waitUntil(60_000) { bar.adminArticles().any { it.name == NAME } }
            val article = bar.adminArticles().first { it.name == NAME }
            assertEquals(listOf("Ceba", "Tomàquet"), article.components.map { it.name })
            assertEquals(
                setOf(
                    AllergenLevel(Allergen.GLUTEN, Presence.CONTAINS),
                    AllergenLevel(Allergen.MILK, Presence.TRACES),
                ),
                article.addedAllergens.toSet(),
            )
        }

        compose.tap("open-roles")
        compose.tap("role-WAITER")
        compose.startShift()
        // This device is a waiter's again: the menu of a table has the article.
        runBlocking {
            withTimeout(60_000) {
                DemoHouse.repository.menu(DemoHouse.id(1)).first { menu ->
                    menu?.categories.orEmpty().any { category -> category.articles.any { it.name == NAME } }
                }
            }
        }
    }

    private fun type(tag: String, text: String) {
        compose.waitForTag(tag)
        // Without focus: the system keyboard would cover what is tapped next.
        compose.onNodeWithTag(tag).performSemanticsAction(SemanticsActions.SetText) { it(AnnotatedString(text)) }
    }

    companion object {
        @BeforeClass
        @JvmStatic
        fun prepare() = DemoHouse.prepare()
    }
}
