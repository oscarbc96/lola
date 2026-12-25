package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Component
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.Presence
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.Variation
import io.github.oscarbc96.lola.core.VariationOption
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ArticleFormTest {
    private val milk = AllergenLevel(Allergen.MILK, Presence.TRACES)
    private val stored = Article(
        id = "a",
        name = "Croquetes",
        category = "Per picar",
        position = 4u,
        price = 850,
        station = Station.KITCHEN,
        course = Course.EXTRA,
        variations = listOf(Variation("Salsa", true, listOf(VariationOption("A part", 0, emptyList()), VariationOption("Extra", 150, listOf(milk))))),
        components = listOf(Component("c", "Ceba", emptyList())),
        reviewed = false,
        addedAllergens = emptyList(),
        usual = false,
    )

    @Test
    fun aPriceIsReadWithACommaOrAPoint() {
        assertEquals(2150L, parseCents("21,50"))
        assertEquals(350L, parseCents(" 3.5 "))
        assertEquals(300L, parseCents("3"))
        listOf("", "x", "1,234", "1,2,3", "-1", "9999999999").forEach { assertNull(it, parseCents(it)) }
    }

    @Test
    fun oneTapContainsTwoTracesThreeNothing() {
        val one = emptyMap<Allergen, Presence>().tapped(Allergen.MILK)
        assertEquals(mapOf(Allergen.MILK to Presence.CONTAINS), one)
        val two = one.tapped(Allergen.MILK)
        assertEquals(mapOf(Allergen.MILK to Presence.TRACES), two)
        assertEquals(emptyMap<Allergen, Presence>(), two.tapped(Allergen.MILK))
    }

    @Test
    fun anArticleComesBackAsItWas() {
        val draft = ArticleDraft.from(stored, Availability.Left(3u), ',')
        assertEquals("8,50", draft.price)
        assertEquals("3", draft.units)
        assertEquals("1,50", draft.variations[0].options[1].supplement)
        assertEquals(stored, draft.toArticle())
    }

    @Test
    fun typedComponentsAreAddedOnceEach() {
        var next = 0
        val draft = ArticleDraft.from(stored, null, ',')
            .copy(pending = " tomàquet, ceba ,, tomàquet")
            .withPending { "n${next++}" }
        assertEquals(listOf("Ceba", "Tomàquet"), draft.components.map { it.name })
        assertEquals("", draft.pending)
    }

    @Test
    fun aNewComponentAsksForTheAllergensAgain() {
        val reviewed = ArticleDraft.from(stored, null, ',').copy(reviewed = true)
        assertFalse(reviewed.copy(pending = "nous").withPending { "n" }.reviewed)
        // Nothing new, nothing to check again.
        assertTrue(reviewed.copy(pending = "ceba, ").withPending { "n" }.reviewed)
    }

    @Test
    fun aNewOptionAsksForTheAllergensAgain() {
        val reviewed = ArticleDraft.from(stored, null, ',').copy(reviewed = true)
        val one = reviewed.withOption(0)
        assertEquals(3, one.variations[0].options.size)
        assertFalse(one.reviewed)
        val group = reviewed.withVariation()
        assertEquals(2, group.variations.size)
        assertFalse(group.reviewed)
    }

    @Test
    fun theAllergensOfAnOptionAreItsOwn() {
        val draft = ArticleDraft.from(stored, null, ',')
            .withOptionAllergens(0, 0, mapOf(Allergen.EGGS to Presence.CONTAINS))
        val options = draft.toArticle().variations[0].options
        assertEquals(listOf(AllergenLevel(Allergen.EGGS, Presence.CONTAINS)), options[0].allergens)
        assertEquals(listOf(milk), options[1].allergens)
    }

    @Test
    fun aNameAndAPriceAreNeeded() {
        val draft = ArticleDraft("n", name = "Aigua", price = "1,80")
        assertTrue(draft.valid)
        assertFalse(draft.copy(name = " ").valid)
        assertFalse(draft.copy(price = "").valid)
        assertFalse(draft.copy(units = "molts").valid)
        val option = { supplement: String -> listOf(VariationDraft("Mida", true, listOf(OptionDraft("Gran", supplement)))) }
        assertTrue(draft.copy(variations = option("+0,50")).valid)
        assertFalse(draft.copy(variations = option("car")).valid)
    }

    @Test
    fun emptyOptionsAndVariationsAreNotKept() {
        val draft = ArticleDraft(
            "n",
            name = "Aigua",
            price = "1,80",
            variations = listOf(VariationDraft(), VariationDraft("Mida", false, listOf(OptionDraft("Gran"), OptionDraft()))),
        )
        assertEquals(listOf(Variation("Mida", false, listOf(VariationOption("Gran", 0, emptyList())))), draft.toArticle().variations)
    }

    @Test
    fun whatIsLeftChangesOnlyWhenTouched() {
        assertNull(leftChange("3", "3"))
        assertEquals(Availability.Left(5u), leftChange("3", "5"))
        assertEquals(Availability.Available, leftChange("3", ""))
    }

    @Test
    fun anArticleNeverReviewedSaysItsAllergensAreMissing() {
        assertEquals(listOf("article-missing-allergens" to emptyMap<String, String>()), articleNotes(false, null))
        assertEquals(emptyList<Pair<String, Map<String, String>>>(), articleNotes(true, Availability.Available))
        assertEquals(
            listOf("article-left" to mapOf("count" to "3"), "article-missing-allergens" to emptyMap()),
            articleNotes(false, Availability.Left(3u)),
        )
        assertEquals(listOf("article-sold-out" to emptyMap<String, String>()), articleNotes(true, Availability.SoldOut))
    }
}
