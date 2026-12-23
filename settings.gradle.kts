pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        // For :sample, which uses the published library: run `./gradlew :tilework:publish` first.
        exclusiveContent {
            forRepository { maven("build/maven") }
            filter { includeModule("io.github.anshuman13", "tilework-compose") }
        }
        google()
        mavenCentral()
    }
}
rootProject.name = "tilework-compose"
include(":tilework", ":gallery", ":sample")
