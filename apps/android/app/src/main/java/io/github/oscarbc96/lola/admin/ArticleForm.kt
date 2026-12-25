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
import java.io.Serializable
import kotlin.math.abs

// The article as it is typed. Serializable: it outlives the PIN screen and a turn of the phone.

internal data class ComponentDraft(
    val id: String,
    val name: String,
    val allergens: Map<Allergen, Presence> = emptyMap(),
) : Serializable {
    fun toComponent() = Component(id, name, allergens.levels())
}

internal data class OptionDraft(
    val name: String = "",
    val supplement: String = "",
    val allergens: Map<Allergen, Presence> = emptyMap(),
) : Serializable {
    /** Only of a valid supplement. */
    fun toOption() =
        VariationOption(name.trim(), requireNotNull(parseSupplement(supplement)), allergens.levels())
}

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
    val usual: Boolean = false,
) : Serializable {
    val valid: Boolean
        get() = name.isNotBlank() &&
            parseCents(price) != null &&
            (units.isBlank() || units.trim().toUIntOrNull() != null) &&
            variations.all { group -> group.options.all { parseSupplement(it.supplement) != null } }

    /** What its components and options hold, which the grid of the article does not change. */
    val held: List<List<AllergenLevel>>
        get() = components.map { it.allergens.levels() } +
            variations.flatMap { group -> group.options.map { it.allergens.levels() } }

    /** The typed components turned into components: commas part them. */
    fun withPending(newId: () -> String): ArticleDraft {
        val there = components.map { it.name }.toSet()
        val typed = pending.split(',')
            .map { it.trim().replaceFirstChar(Char::uppercase) }
            .filter { it.isNotEmpty() && it !in there }
            .distinct()
        // Nobody has checked the allergens of a component just added.
        return copy(
            components = components + typed.map { ComponentDraft(newId(), it) },
            pending = "",
            reviewed = reviewed && typed.isEmpty(),
        )
    }

    // Nobody has checked the allergens of an option just added either.
    fun withVariation(): ArticleDraft = copy(variations = variations + VariationDraft(), reviewed = false)

    fun withOption(variation: Int): ArticleDraft =
        changing(variation) { it.copy(options = it.options + OptionDraft()) }.copy(reviewed = false)

    fun withOptionAllergens(variation: Int, option: Int, chosen: Map<Allergen, Presence>): ArticleDraft =
        changing(variation) { group ->
            group.copy(options = group.options.mapIndexed { i, it -> if (i == option) it.copy(allergens = chosen) else it })
        }

    private fun changing(variation: Int, change: (VariationDraft) -> VariationDraft) =
        copy(variations = variations.mapIndexed { i, it -> if (i == variation) change(it) else it })

    /** Only of a [valid] draft. */
    fun toArticle(): Article = Article(
        id = id,
        name = name.trim(),
        category = category.trim(),
        position = position,
        price = requireNotNull(parseCents(price)),
        station = station,
        course = course,
        variations = variations.mapNotNull { group ->
            val options = group.options.filter { it.name.isNotBlank() }
            Variation(
                group.name.trim(),
                group.required,
                options.map { it.toOption() },
            ).takeIf { group.name.isNotBlank() || options.isNotEmpty() }
        },
        components = components.map { it.toComponent() },
        reviewed = reviewed,
        addedAllergens = added.levels(),
        usual = usual,
    )

    companion object {
        fun from(article: Article, left: Availability?, separator: Char) = ArticleDraft(
            id = article.id,
            name = article.name,
            price = typed(article.price, separator),
            units = (left as? Availability.Left)?.count?.toString().orEmpty(),
            category = article.category,
            station = article.station,
            course = article.course,
            position = article.position,
            components = article.components.map { ComponentDraft(it.id, it.name, it.allergens.byAllergen()) },
            variations = article.variations.map { group ->
                VariationDraft(
                    group.name,
                    group.required,
                    group.options.map {
                        OptionDraft(
                            it.name,
                            if (it.supplement == 0L) "" else typed(it.supplement, separator),
                            it.allergens.byAllergen(),
                        )
                    },
                )
            },
            reviewed = article.reviewed,
            added = article.addedAllergens.byAllergen(),
            usual = article.usual,
        )
    }
}

private val PRICE = Regex("""(\d{1,6})(?:[.,](\d{1,2}))?""")

/** A price as typed, in cents; `null` when it is not one. */
internal fun parseCents(text: String): Long? {
    val (units, cents) = PRICE.matchEntire(text.trim())?.destructured ?: return null
    return units.toLong() * 100 + cents.padEnd(2, '0').toLong()
}

/** What an option adds or takes off; blank is nothing. */
internal fun parseSupplement(text: String): Long? {
    val typed = text.trim()
    if (typed.isEmpty()) return 0
    val cents = parseCents(typed.removePrefix(if (typed.startsWith('-')) "-" else "+")) ?: return null
    return if (typed.startsWith('-')) -cents else cents
}

internal fun typed(cents: Long, separator: Char): String {
    val sign = if (cents < 0) "-" else ""
    return "$sign${abs(cents) / 100}$separator${(abs(cents) % 100).toString().padStart(2, '0')}"
}

internal fun Map<Allergen, Presence>.levels(): List<AllergenLevel> =
    entries.sortedBy { it.key }.map { AllergenLevel(it.key, it.value) }

internal fun List<AllergenLevel>.byAllergen(): Map<Allergen, Presence> = associate { it.allergen to it.presence }

/** One tap contains, two traces, three nothing. */
internal fun Map<Allergen, Presence>.tapped(allergen: Allergen): Map<Allergen, Presence> = when (get(allergen)) {
    null -> this + (allergen to Presence.CONTAINS)
    Presence.CONTAINS -> this + (allergen to Presence.TRACES)
    Presence.TRACES -> this - allergen
}

/** What to change of what is left, or `null` when it was not touched. */
internal fun leftChange(before: String, after: String): Availability? {
    if (before.trim() == after.trim()) return null
    val count = after.trim().toUIntOrNull() ?: return Availability.Available
    return if (count == 0u) Availability.SoldOut else Availability.Left(count)
}

/** The ids of the words under the name in the list, with what is left when it counts. */
internal fun articleNotes(reviewed: Boolean, left: Availability?): List<Pair<String, Map<String, String>>> = listOfNotNull(
    when (left) {
        Availability.SoldOut -> "article-sold-out" to emptyMap()
        is Availability.Left -> "article-left" to mapOf("count" to left.count.toString())
        Availability.Available, null -> null
    },
    ("article-missing-allergens" to emptyMap<String, String>()).takeUnless { reviewed },
)
