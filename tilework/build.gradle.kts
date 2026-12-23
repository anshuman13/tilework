import io.github.anshuman13.tilework.tokens.DocsGen
import io.github.anshuman13.tilework.tokens.TokenGen
import kotlinx.validation.KotlinApiBuildTask
import kotlinx.validation.KotlinApiCompareTask
import org.jetbrains.kotlin.gradle.tasks.KotlinJvmCompile

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
    id("org.jetbrains.dokka")
    `maven-publish`
    signing
}

group = "io.github.anshuman13"

// The licences of the fonts and icons travel inside the library.
abstract class Notices : DefaultTask() {
    @get:InputFiles @get:PathSensitive(PathSensitivity.NAME_ONLY) abstract val texts: ConfigurableFileCollection
    @get:OutputDirectory abstract val out: DirectoryProperty

    @TaskAction fun copy() = texts.forEach { it.copyTo(out.file("META-INF/tilework/${it.name}").get().asFile, true) }
}
val notices = tasks.register<Notices>("notices") { texts.from(rootProject.files("NOTICES", "LICENSE")) }
androidComponents.onVariants { it.sources.resources?.addGeneratedSourceDirectory(notices, Notices::out) }

android {
    namespace = "io.github.anshuman13.tilework"
    compileSdk = 36
    resourcePrefix = "tilework_"

    defaultConfig { minSdk = 26 }

    buildFeatures { compose = true }
    publishing { singleVariant("release") { withSourcesJar() } }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin { explicitApi() }

// `./gradlew :tilework:compileDebugKotlin --rerun -PcomposeReports` writes what Compose can skip to build/compose.
if (providers.gradleProperty("composeReports").isPresent) {
    composeCompiler { reportsDestination = layout.buildDirectory.dir("compose") }
}

dependencies {
    val bom = platform("androidx.compose:compose-bom:2026.03.01")
    api(bom)
    api("androidx.compose.ui:ui")
    api("androidx.compose.foundation:foundation")
    api("androidx.compose.animation:animation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.12.4")
    implementation("androidx.core:core-ktx:1.17.0")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.10.0")
    implementation("org.commonmark:commonmark:0.24.0")
    implementation("org.commonmark:commonmark-ext-gfm-tables:0.24.0")
    implementation("org.commonmark:commonmark-ext-gfm-strikethrough:0.24.0")

    debugImplementation("androidx.compose.ui:ui-tooling-preview")

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.12.0")
}

// `./gradlew :tilework:dokkaGenerate` writes the documentation to build/dokka/html; anything undocumented fails it.
dokka {
    moduleName = "Tilework"
    dokkaPublications.configureEach { failOnWarning = true }
    dokkaSourceSets.configureEach {
        samples.from("src/samples/kotlin")
        reportUndocumented = true
        sourceLink {
            localDirectory = file("src/main/kotlin")
            remoteUrl("https://github.com/anshuman13/tilework-compose/blob/v$version/tilework/src/main/kotlin")
        }
    }
}

val javadocJar = tasks.register<Jar>("javadocJar") {
    archiveClassifier = "javadoc"
    from(tasks.named("dokkaGeneratePublicationHtml"))
}

// `./gradlew :tilework:publish` writes the library with its sources and documentation to build/maven, a folder any web server can serve.
publishing {
    repositories { maven(rootProject.layout.buildDirectory.dir("maven")) { name = "folder" } }
    publications.register<MavenPublication>("release") {
        artifactId = "tilework-compose"
        afterEvaluate { from(components["release"]) }
        artifact(javadocJar)
        pom {
            name = "Tilework"
            description = "Calm phone components for Jetpack Compose"
            url = "https://github.com/anshuman13/tilework-compose"
            licenses {
                license {
                    name = "MIT"
                    url = "https://opensource.org/license/mit"
                }
            }
            developers { developer { id = "anshuman13" } }
            scm {
                url = "https://github.com/anshuman13/tilework-compose"
                connection = "scm:git:https://github.com/anshuman13/tilework-compose.git"
                developerConnection = "scm:git:ssh://git@github.com/anshuman13/tilework-compose.git"
            }
        }
    }
}

// Signs only where the key is given, as in the release workflow.
signing {
    val key = providers.environmentVariable("SIGNING_KEY").orNull
    if (key != null) {
        useInMemoryPgpKeys(key, providers.environmentVariable("SIGNING_PASSWORD").orNull)
        sign(publishing.publications["release"])
    }
}

// The public API in api/tilework.api: `apiCheck` compares, `apiDump` writes it after a wanted change. The validator's
// own plugin does not see the Kotlin support of the Android plugin, so its tasks are set up here.
val validator = configurations.create("validator")
dependencies {
    validator("org.jetbrains.kotlin:kotlin-metadata-jvm:2.4.21")
    validator("org.ow2.asm:asm:9.9")
    validator("org.ow2.asm:asm-tree:9.9")
    validator("io.github.java-diff-utils:java-diff-utils:4.12")
}
val apiFile = layout.projectDirectory.file("api/tilework.api")
val apiBuild = tasks.register<KotlinApiBuildTask>("apiBuild") {
    inputClassesDirs.from(tasks.named("compileReleaseKotlin").map { (it as KotlinJvmCompile).destinationDirectory })
    // Holders of lambdas that Compose makes for each file; no app can use them.
    ignoredClasses = fileTree("src/main/kotlin").map { "${android.namespace}.ComposableSingletons\$${it.nameWithoutExtension}Kt" }.toSet()
    outputApiFile = layout.buildDirectory.file("api/tilework.api")
    runtimeClasspath.from(validator)
}
tasks.register<KotlinApiCompareTask>("apiCheck") {
    mustRunAfter("apiDump")
    projectApiFile = apiFile
    generatedApiFile = apiBuild.flatMap { it.outputApiFile }
}
tasks.register<Copy>("apiDump") {
    from(apiBuild)
    into(apiFile.asFile.parentFile)
}

// The examples in the documentation, with their previews; they are not part of the release.
android.sourceSets.getByName("debug").kotlin.directories += "src/samples/kotlin"

// The generator is compiled into the tests too, so they can compare its output with the committed files.
android.sourceSets.getByName("test").kotlin.directories += "../buildSrc/src/main/kotlin"

tasks.withType<Test>().configureEach {
    inputs.files(rootProject.fileTree("tokens"), fileTree("src"), rootProject.fileTree("docs/components"))
        .withPropertyName("filesReadByTests").withPathSensitivity(PathSensitivity.RELATIVE)
}

tasks.register("generateTokens") {
    description = "Writes the Kotlin colours, sizes and icon names from the files in tokens/."
    val tokens = rootProject.file("tokens")
    val sources = file("src/main/kotlin")
    inputs.dir(tokens)
    outputs.files(TokenGen.OUTPUTS.map { sources.resolve(it) })
    doLast { TokenGen.generate(tokens).forEach { (path, text) -> sources.resolve(path).writeText(text) } }
}

tasks.register("generateDocs") {
    description = "Writes the examples and the API part of the pages in docs/components from the code."
    val pages = rootProject.fileTree("docs/components") { include("*.md") }
    val code = file("src/main/kotlin")
    val samples = file("src/samples/kotlin")
    outputs.upToDateWhen { false }
    doLast {
        val docs = DocsGen(code, samples)
        pages.forEach { it.writeText(docs.page(it.readText())) }
    }
}
