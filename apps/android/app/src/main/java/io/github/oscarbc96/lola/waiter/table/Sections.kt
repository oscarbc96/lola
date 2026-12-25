package io.github.oscarbc96.lola.waiter.table

import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.SectionView
import io.github.oscarbc96.lola.waiter.courseName

/** The name of a course in a tag or a test: "starters". */
internal fun key(course: Course?): String = course?.name?.lowercase() ?: "now"

/** The sections of a table by id, with a number on the second extra and on. */
internal fun LolaRepository.titles(sections: List<SectionView>): Map<String, String> {
    var extras = 0
    return sections.associate { section ->
        val name = courseName(section.course)
        section.id to if (section.course == Course.EXTRA && ++extras > 1) {
            text("section-numbered", "section" to name, "number" to extras.toString())
        } else {
            name
        }
    }
}

/** A section as a button or a sentence names it: "segons". */
internal fun LolaRepository.marchName(course: Course): String =
    text("march-name-" + course.name.lowercase())
