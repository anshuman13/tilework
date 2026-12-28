plugins {
    id("com.android.library") version "9.5.1" apply false
    id("com.android.application") version "9.5.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21" apply false
    id("io.github.takahirom.roborazzi") version "1.79.0" apply false
    id("org.jetbrains.dokka") version "2.3.1" apply false
    id("org.jetbrains.kotlinx.binary-compatibility-validator") version "0.18.2" apply false
    id("io.gitlab.arturbosch.detekt") version "1.23.8" apply false
}

subprojects {
    apply(plugin = "io.gitlab.arturbosch.detekt")
    extensions.configure<io.gitlab.arturbosch.detekt.extensions.DetektExtension> {
        buildUponDefaultConfig = true
        parallel = true
        config.setFrom(rootProject.file("detekt.yml"))
        // Old findings; a new one fails. `./gradlew detektBaseline` writes it again.
        baseline = file("detekt-baseline.xml")
        source.setFrom("src")
        autoCorrect = providers.gradleProperty("format").isPresent
    }
    val generated = listOf("Colors", "ContrastRules", "Palettes", "ThemeShapes").map { "**/colors/$it.kt" } + 
        listOf("**/Tokens.kt", "**/Shape.kt", "**/Codicons.kt", "**/FileNames.kt")
    tasks.withType<io.gitlab.arturbosch.detekt.DetektCreateBaselineTask>().configureEach { exclude(generated) }
    tasks.withType<io.gitlab.arturbosch.detekt.Detekt>().configureEach {
        exclude(generated)
        reports {
            html.required = false
            md.required = false
            sarif.required = false
            txt.required = false
            xml.required = false
        }
    }
    dependencies {
        "detektPlugins"("io.gitlab.arturbosch.detekt:detekt-formatting:1.23.8")
        "detektPlugins"("io.nlopez.compose.rules:detekt:0.4.28")
    }
}
