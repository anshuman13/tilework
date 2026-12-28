package io.github.anshuman13.tilework

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp

/**
 * The coloured icon of a file or folder, by its name. The colours are the same in every theme.
 *
 * @param name The name or path of the file, or the name of the folder.
 * @param folder Whether it is a folder.
 * @param open Whether the folder is open.
 * @param size The width and height. It does not grow with the text size.
 * @param desc What TalkBack reads; null when text beside it says the same.
 * @sample io.github.anshuman13.tilework.samples.FileIconSample
 */
@Composable
public fun FileIcon(
    name: String,
    modifier: Modifier = Modifier,
    folder: Boolean = false,
    open: Boolean = false,
    size: Dp = Tokens.icon,
    desc: String? = null
) {
    val kind = remember(name, folder, open) {
        if (folder) FileKind(if (open) "folder-open" else "folder", folderColor(name), true) else fileKindOf(name)
    }
    if (kind.glyph) {
        FileGlyphIcon(FileNames.glyphs.getValue(kind.icon), kind.color, size, desc, modifier)
    } else {
        TileworkIcon(kind.icon, desc, size, modifier, kind.color)
    }
}

/** The icon of a file, without drawing it. */
@Immutable
public data class FileKind(
    /** The name of a drawing for files, such as "kotlin", or of a [TileworkIcon]. */
    public val icon: String,
    /** Its colour, the same in every theme. */
    public val color: Color,
    /** Whether it is a drawing that only [FileIcon] has. */
    public val glyph: Boolean
)

/** The icon of a file by its name or path. */
public fun fileKindOf(name: String): FileKind =
    FileNames.files.first(name.substringAfterLast('/')) ?: FileNames.file

/** The colour of a folder by its name. */
public fun folderColor(name: String): Color = FileNames.folders.first(name) ?: FileNames.folder

private fun <T> List<FileRule<T>>.first(name: String): T? = name.lowercase().let { low ->
    firstOrNull { it.fits(low) }?.gives
}

/** Which names an icon or a colour is for. One of the lists has to fit. */
internal class FileRule<T>(
    val gives: T,
    // The name, with or without its last ending.
    val named: List<String> = emptyList(),
    val whole: List<String> = emptyList(),
    val starts: List<String> = emptyList(),
    val ends: List<String> = emptyList(),
    val has: List<String> = emptyList()
) {
    fun fits(name: String): Boolean = name in named || name.substringBeforeLast('.') in named || name in whole ||
        starts.any { name.startsWith(it) } || ends.any { name.endsWith(it) } || has.any { it in name }
}

/** A drawing: the box it lies in, and its parts as path data, each with how much of it shows. */
internal class FileGlyph(val x: Float, val y: Float, val w: Float, val h: Float, val parts: List<Pair<String, Float>>)

@Composable
private fun FileGlyphIcon(glyph: FileGlyph, color: Color, size: Dp, desc: String?, modifier: Modifier = Modifier) {
    val paths = remember(glyph) { glyph.parts.map { (d, part) -> PathParser().parsePathString(d).toPath() to part } }
    Canvas(
        modifier.size(size).then(
            if (desc != null) Modifier.semantics { contentDescription = desc } else Modifier.clearAndSetSemantics {}
        )
    ) {
        val k = this.size.minDimension / maxOf(glyph.w, glyph.h)
        // In the middle, also when it is not as wide as it is high.
        val left = (this.size.width / k - glyph.w) / 2 - glyph.x
        val top = (this.size.height / k - glyph.h) / 2 - glyph.y
        scale(k, pivot = Offset.Zero) {
            translate(left, top) { paths.forEach { (path, part) -> drawPath(path, color, part) } }
        }
    }
}
