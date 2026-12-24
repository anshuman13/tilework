package io.github.anshuman13.tilework.sample

import androidx.compose.runtime.mutableStateListOf
import java.time.LocalDate

val NOTEBOOKS = listOf("Home", "Garden", "Trips")

data class Note(val id: Int, val title: String, val text: String, val notebook: String, val day: LocalDate)

class Notes(private val today: LocalDate) {
    val all = mutableStateListOf(
        Note(1, "Seeds to order", "Beans, dill and two kinds of kale.", "Garden", today),
        Note(2, "Train to the coast", "Leaves at 9:12. Seats 41 and 42.", "Trips", today),
        Note(3, "Paint for the hall", "The warm white, five litres.", "Home", today.minusDays(1)),
        Note(4, "Water the lemon tree", "Every third day while it is warm.", "Garden", today.minusDays(3)),
        Note(5, "Packing list", "Rain jacket, charger, the good thermos.", "Trips", today.minusDays(3)),
        Note(6, "Bread that worked", "Half rye, a long night in the fridge.", "Home", today.minusDays(3)),
        Note(7, "Bird box", "Hole of 32 mm, facing east.", "Garden", today.minusDays(5)),
    )

    fun add(title: String, text: String, notebook: String) =
        all.add(0, Note((all.maxOfOrNull { it.id } ?: 0) + 1, title, text, notebook, today))

    fun find(query: String) = all.filter { query.isBlank() || "${it.title} ${it.text}".contains(query.trim(), true) }

    fun lastWeek() = (6L downTo 0L).map { back ->
        val day = today.minusDays(back)
        day to all.count { it.day == day }
    }
}
