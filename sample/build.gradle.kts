plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
    id("io.github.takahirom.roborazzi")
}

android {
    namespace = "io.github.anshuman13.tilework.sample"
    compileSdk = 36

    defaultConfig {
        applicationId = "io.github.anshuman13.tilework.sample"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = version.toString()
    }

    // Built to see that the library needs no R8 rules of its own; signed with the debug key and never shipped.
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = signingConfigs.getByName("debug")
        }
    }

    buildFeatures { compose = true }
    testOptions { unitTests.isIncludeAndroidResources = true }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

// The library comes from build/maven, as in any other app: run `./gradlew :tilework:publish` first, on its own.
dependencies {
    implementation("io.github.anshuman13.tilework:tilework:$version")
    implementation("androidx.activity:activity-compose:1.12.4")

    testImplementation("junit:junit:4.13.2")
    testImplementation("androidx.compose.ui:ui-test-junit4")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("org.robolectric:robolectric:4.18.1")
    testImplementation("io.github.takahirom.roborazzi:roborazzi:1.79.0")
    testImplementation("io.github.takahirom.roborazzi:roborazzi-compose:1.79.0")
}

// `./gradlew :sample:recordRoborazziDebug` draws the pictures again.
tasks.withType<Test>().configureEach { maxHeapSize = "2g" }
