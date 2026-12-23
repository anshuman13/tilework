package io.github.anshuman13.tilework.tokens

import java.io.File

/** Fills the pages in docs/components: the code between example markers, and everything below the heading API. */
class DocsGen(code: File, samples: File) {
    class Param(val name: String, val type: String, val default: String?, val doc: String)
    class Item(val name: String, val kind: String, val signature: String, val doc: String, val rows: List<Param>, val component: Boolean)

    private val sources = texts(code)
    private val examples = texts(samples).flatMap { EXAMPLE.findAll(it) }.associate { it.groupValues[1] to it.groupValues[2].trimIndent() }
    val items: Map<String, List<Item>> = sources.flatMap(::items).groupBy { it.name }

    fun page(text: String): String {
        val filled = MARKER.replace(text) { m ->
            val code = requireNotNull(examples[m.groupValues[1]]) { "no example ${m.groupValues[1]}" }
            "<!-- code: ${m.groupValues[1]} -->\n```kotlin\n$code\n```\n<!-- end -->"
        }
        val body = filled.substringBefore("\n## API\n").trimEnd()
        return "$body\n\n## API\n\n" + front(text).list("names").joinToString("\n") { name ->
            val found = requireNotNull(items[name]) { "no public $name in the library" }
            "### $name\n\n" + found.joinToString("\n") { api(it) }
        }
    }

    private fun api(item: Item): String = buildString {
        if (item.doc.isNotEmpty()) appendLine(item.doc).appendLine()
        when {
            item.kind == "enum" -> appendLine("Values: ${item.rows.joinToString { "`${it.name}`" }}.")
            item.component || item.kind == "class" && item.rows.isNotEmpty() -> table(item)
            else -> appendLine("```kotlin\n${item.signature}\n```")
        }
    }

    private fun StringBuilder.table(item: Item) {
        appendLine("| Name | Type | Default | What it does |")
        appendLine("|---|---|---|---|")
        item.rows.forEach { row ->
            require(row.doc.isNotEmpty()) { "${item.name}: ${row.name} has no @param line" }
            appendLine("| `${row.name}` | ${cell(row.type)} | ${row.default?.let(::cell) ?: "required"} | ${row.doc.replace("|", "\\|")} |")
        }
    }

    private fun cell(code: String) = "`${code.replace("|", "\\|")}`"

    private fun items(text: String): List<Item> = DECLARATION.findAll(text).map { m ->
        val (comment, notes, words, name) = m.destructured
        val lines = comment.lines().map { it.trim().removePrefix("/**").removeSuffix("*/").trim().removePrefix("*").trim() }
        val tags = lines.joinToString("\n").trim().split(Regex("""\n(?=@)""")).map { it.trim() }
        val doc = plain(tags.first().takeUnless { it.startsWith("@") }.orEmpty())
        val told = tags.filter { it.startsWith("@param ") }.associate {
            val line = it.removePrefix("@param ").replace('\n', ' ')
            line.substringBefore(' ') to plain(line.substringAfter(' '))
        }
        val rest = text.substring(m.range.last + 1)
        val kind = when {
            "enum" in words -> "enum"
            "class" in words || "object" in words -> "class"
            "fun" in words -> "fun"
            else -> "val"
        }
        val inside = if (rest.startsWith("(")) balanced(rest) else ""
        val rows = when (kind) {
            "enum" -> entries(rest)
            "class" -> split(inside).mapNotNull(::property) + members(rest.drop(if (rest.startsWith("(")) inside.length + 2 else 0))
            "fun" -> split(inside).map { param(it, told) }
            else -> emptyList()
        }
        val tail = rest.drop(if (rest.startsWith("(")) inside.length + 2 else 0)
        val result = if (kind == "class") "" else RESULT.find(tail)?.value?.trimEnd().orEmpty()
        val start = m.value.substring(m.value.indexOf("public ", comment.length + notes.length)).removePrefix("public ")
        val list = if (inside.isEmpty()) "" else split(inside).joinToString { it.trim().replace(SPACE, " ") }
        val signature = start + (if (rest.startsWith("(")) "($list)" else "") + result
        Item(name, kind, signature, doc, rows, kind == "fun" && "@Composable" in notes && name.first().isUpperCase())
    }.toList()

    private fun param(text: String, told: Map<String, String>): Param {
        val line = text.trim().replace(SPACE, " ")
        val name = line.substringBefore(':').trim()
        val (type, default) = typed(line.substringAfter(':').trim())
        return Param(name, type, default, told[name] ?: COMMON[name].orEmpty())
    }

    private fun property(text: String): Param? {
        val m = PROPERTY.find(text.trim()) ?: return null
        val (type, default) = typed(m.groupValues[3].trim().replace(SPACE, " "))
        return Param(m.groupValues[2], type, default, plain(m.groupValues[1]))
    }

    // What can be read or called on an object, such as SnackState.dismiss.
    private fun members(rest: String): List<Param> {
        if (!rest.substringBefore('\n').endsWith("{")) return emptyList()
        val body = rest.substringBefore("\n}\n")
        return MEMBER.findAll(body).map { m ->
            val (doc, suspended, word, name, more) = m.destructured
            val type = if (word == "fun") "${suspended}fun(${balanced(more)})" else more.removePrefix(":").substringBefore(" get()").substringBefore(" = ").trim()
            Param(name, type, "", plain(doc))
        }.map { Param(it.name, it.type, "none", it.doc) }.toList()
    }

    private fun entries(rest: String): List<Param> {
        val body = rest.substringAfter('{').substringBefore(';').substringBefore("}")
        return split(body.replace(COMMENT, "")).map { it.trim().substringBefore('(') }.filter { it.isNotEmpty() }.map { Param(it, "", null, "") }
    }

    private fun typed(text: String): Pair<String, String?> {
        val at = split(text, " = ").first().length
        return text.take(at).trim() to text.drop(at).removePrefix(" = ").trim().ifEmpty { null }
    }

    private fun plain(text: String) = text.trim().replace(SPACE, " ")
        .replace(Regex("""\[([^\]]+)]\[[^\]]+]"""), "`$1`").replace(Regex("""\[([\w.]+)]"""), "`$1`")

    companion object {
        private val SPACE = Regex("""\s+""")
        private val COMMENT = Regex("""/\*\*[\s\S]*?\*/|//.*""")
        private val EXAMPLE = Regex("""internal fun (\w+Sample)\(\) \{\n([\s\S]*?)\n\}\n""")
        private val MARKER = Regex("""<!-- code: (\w+) -->[\s\S]*?<!-- end -->""")
        private val RESULT = Regex("""^: [^={\n]+""")
        private val DECLARATION = Regex(
            """((?:/\*\*(?:(?!\*/)[\s\S])*\*/)?)\n((?:@.*\n)*)public ((?:enum |data |suspend |const )*(?:class|object|fun|val)) """ +
                """(?:<[^>]+> )?(?:[A-Z]\w*(?:<[^>]+>)?\.)?(\w+)"""
        )
        private val PROPERTY = Regex("""^(?:/\*\*([\s\S]*?)\*/\s*)?public val (\w+): ([\s\S]+)$""")
        private val MEMBER = Regex("""\n {4}/\*\*([\s\S]*?)\*/\n {4}public (suspend |operator )?(fun|val) (\w+)([^\n]*)""")
        private val COMMON = mapOf(
            "modifier" to "Size, place and semantics from the outside.",
            "text" to "The words it shows.",
            "onClick" to "Runs after a tap.",
            "enabled" to "Off when false: faded, and it takes no taps.",
            "label" to "The name above or beside it, which TalkBack reads.",
            "hint" to "A muted line below it that helps to fill it in.",
            "error" to "What is wrong, in red below it in place of the hint.",
            "placeholder" to "Muted text while it is empty.",
            "onDismiss" to "Runs when it is closed with Back or a tap outside; take it off the page here.",
            "content" to "What stands inside it.",
        )

        private fun texts(dir: File) = dir.walkTopDown().filter { it.extension == "kt" }.sortedBy { it.path }.map { it.readText() }.toList()

        // The text between the first bracket and the one that closes it.
        private fun balanced(text: String): String {
            var depth = 0
            text.forEachIndexed { i, ch ->
                if (ch == '(') depth++
                if (ch == ')' && --depth == 0) return text.substring(1, i)
            }
            error("no closing bracket: ${text.take(60)}")
        }

        // Cuts at each sign that stands outside brackets, strings and comments.
        private fun split(text: String, sign: String = ","): List<String> {
            val safe = text.replace("->", "\u0001\u0001")
                .replace(Regex("""/\*\*[\s\S]*?\*/|"[^"\n]*"""")) { "\u0001".repeat(it.value.length) }
            val parts = mutableListOf<String>()
            var depth = 0
            var from = 0
            safe.indices.forEach { i ->
                if (safe[i] in "(<[{") depth++
                if (safe[i] in ")>]}") depth--
                if (depth == 0 && i >= from && safe.startsWith(sign, i)) {
                    parts += text.substring(from, i)
                    from = i + sign.length
                }
            }
            return (parts + text.substring(from)).filter { it.isNotBlank() }
        }

        fun front(page: String): Map<String, String> = page.substringAfter("---\n").substringBefore("\n---").lines()
            .associate { it.substringBefore(": ") to it.substringAfter(": ").trim() }

        fun Map<String, String>.list(key: String) = this[key].orEmpty().removeSurrounding("[", "]").split(",").map { it.trim() }
            .filter { it.isNotEmpty() }
    }
}
