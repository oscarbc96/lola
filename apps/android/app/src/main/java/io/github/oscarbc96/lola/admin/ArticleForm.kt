package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.Presence
import io.github.oscarbc96.lola.core.Station
import java.io.Serializable

// The article as it is typed. Serializable: it outlives the PIN screen and a turn of the phone.

internal data class ComponentDraft(
    val id: String,
    val name: String,
    val allergens: Map<Allergen, Presence> = emptyMap(),
) : Serializable

internal data class OptionDraft(val name: String = "", val supplement: String = "") : Serializable

internal data class VariationDraft(
    val name: String = "",
    val required: Boolean = true,
    val options: List<OptionDraft> = listOf(OptionDraft()),
) : Serializable

internal data class ArticleDraft(
    val id: String,
    val name: String = "",
    val price: String = "",
    /** How many are left today; blank is no limit. */
    val units: String = "",
    val category: String = "",
    val station: Station = Station.KITCHEN,
    val course: Course? = Course.STARTERS,
    val position: UInt = 0u,
    val components: List<ComponentDraft> = emptyList(),
    /** Components typed and not added yet. */
    val pending: String = "",
    val variations: List<VariationDraft> = emptyList(),
    val reviewed: Boolean = false,
    val added: Map<Allergen, Presence> = emptyMap(),
) : Serializable {
    val valid: Boolean get() = TODO()

    /** The typed components turned into components: commas part them. */
    fun withPending(newId: () -> String): ArticleDraft = TODO()

    fun toArticle(): Article = TODO()

    companion object {
        fun from(article: Article, left: Availability?, separator: Char): ArticleDraft = TODO()
    }
}

/** A price as typed, in cents; `null` when it is not one. */
internal fun parseCents(text: String): Long? = TODO()

/** One tap contains, two traces, three nothing. */
internal fun Map<Allergen, Presence>.tapped(allergen: Allergen): Map<Allergen, Presence> = TODO()

/** What to change of what is left, or `null` when it was not touched. */
internal fun leftChange(before: String, after: String): Availability? = TODO()

/** The ids of the words under the name in the list, with what is left when it counts. */
internal fun articleNotes(reviewed: Boolean, left: Availability?): List<Pair<String, Map<String, String>>> = TODO()
