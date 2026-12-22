import io.github.anshuman13.tilework.tokens.TokenGen

plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}

group = "io.github.anshuman13.tilework"

android {
    namespace = "io.github.anshuman13.tilework"
    compileSdk = 36
    resourcePrefix = "tilework_"

    defaultConfig { minSdk = 26 }

    buildFeatures { compose = true }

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

    testImplementation("junit:junit:4.13.2")
    testImplementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.12.0")
}

// The generator is compiled into the tests too, so they can compare its output with the committed files.
android.sourceSets.getByName("test").kotlin.srcDir("../buildSrc/src/main/kotlin")

tasks.withType<Test>().configureEach {
    inputs.files(rootProject.fileTree("tokens"), fileTree("src/main/kotlin"), fileTree("src/test/fixtures"))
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
