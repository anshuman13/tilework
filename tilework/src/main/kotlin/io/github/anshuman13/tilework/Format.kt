package io.github.anshuman13.tilework

/** A count with its English word, such as "1 file" and "2 files"; give [many] when the plural is not word + s. */
public fun plural(n: Int, word: String, many: String = word + "s"): String = "$n ${if (n == 1) word else many}"
