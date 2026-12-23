plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("io.github.takahirom.roborazzi")
}

android {
    namespace = "io.github.anshuman13.tilework.gallery"
    compileSdk = 36

    defaultConfig {
        applicationId = "io.github.anshuman13.tilework.gallery"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = version.toString()
    }

    buildFeatures { compose = true }
    testOptions { unitTests.isIncludeAndroidResources = true }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(project(":tilework"))
    implementation("androidx.activity:activity-compose:1.12.4")

    testImplementation("junit:junit:4.13.2")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.79.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.79.0")
}

// `./gradlew :gallery:recordRoborazziDebug` draws the pictures again; with `-PcomparePictures` it compares them.
val comparePictures = providers.gradleProperty("comparePictures").isPresent
tasks.withType<Test>().configureEach {
    maxHeapSize = "3g"
    systemProperty("comparePictures", comparePictures)
    if (comparePictures) inputs.dir("pictures").withPathSensitivity(PathSensitivity.RELATIVE)
    inputs.files(rootProject.fileTree("tilework/src/main/kotlin"), fileTree("src/main/kotlin"), rootProject.fileTree("docs/components"))
        .withPropertyName("filesReadByTests").withPathSensitivity(PathSensitivity.RELATIVE)
}
