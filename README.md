# Tilework for Compose

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Android 8.0 or later](https://img.shields.io/badge/minSdk-26-green)

Phone components for Jetpack Compose: controls, fields, lists, sheets, charts and Markdown, in a light and a dark theme that take your own accent colour.

![Controls in the light theme](gallery/pictures/controls-light.png)

## Use it

The library is not on Maven Central yet. With JDK 17 and the Android SDK (`JAVA_HOME` and `ANDROID_HOME` set), build it into a local folder:

```sh
./gradlew :tilework:publish
```

Then add that folder, `build/maven`, to the repositories in the `settings.gradle.kts` of your app, and the library to its dependencies:

```kotlin
maven("path/to/tilework-compose/build/maven")
```

```kotlin
implementation("io.github.anshuman13:tilework-compose:0.1.0")
```

Wrap the app in the theme once:

```kotlin
val mint = Color(0xFF7FD6B4)
val pine = Color(0xFF00664B)

setContent {
    TileworkTheme(
        dark = DarkColors.withAccent(mint, inverse = pine),
        light = LightColors.withAccent(pine, inverse = mint)
    ) {
        AppScaffold { inset ->
            Button("Save", onClick = {}, Modifier.padding(inset))
        }
    }
}
```

`Contrast.check(colors)` in a test of your app tells you which of your colours are hard to read.

## Icons

Components take an icon by its name, such as `TileworkIcon("calendar")` or `IconBtn("trash", "Delete", onClick = {})`. The names are those of [Codicons](https://microsoft.github.io/vscode-codicons/dist/codicon.html); common ones such as `search` and `copy` are drawn with [Lucide](https://lucide.dev) icons. An unknown name draws nothing.

## Change the library and your app together

Put the path of this folder in the `local.properties` of your app:

```properties
tilework=../tilework-compose
```

and this at the end of its `settings.gradle.kts`. Gradle then builds the library from source in place of the published one:

```kotlin
val local = java.util.Properties()
file("local.properties").takeIf { it.exists() }?.inputStream()?.use { local.load(it) }
local.getProperty("tilework")?.let {
    includeBuild(it) {
        dependencySubstitution {
            substitute(module("io.github.anshuman13:tilework-compose")).using(project(":tilework"))
        }
    }
}
```

Both builds need the same version of the Android Gradle plugin, now 9.5.1.

## Look around

- `gallery` is an app with a page for every component; its pictures are in `gallery/pictures`.
- `sample` is a small notes app that uses the published library.
- `./gradlew :tilework:dokkaGenerate` writes the documentation, with an example for each component, to `tilework/build/dokka/html`.
- [docs/components.md](docs/components.md) says which component to use when.
- [docs/foundations.md](docs/foundations.md) has the rules for colour, text, layout, states and motion.
- [docs/components](docs/components) has a page for every component, with pictures, examples and its parameters.
- `site` turns those pages into a website; [CONTRIBUTING.md](CONTRIBUTING.md#the-site) says how to build it.

## Versions and support

Versions are `0.x` for now. A change that breaks your code raises the middle number and has a line starting with "Breaking:" in [CHANGELOG.md](CHANGELOG.md). Only the newest version gets fixes.

The library needs Android 8.0 (API 26) or later and is built with Kotlin 2.4 and the Compose BOM 2026.03.01.

## Help

Questions and bugs go to the issues, security problems to [SECURITY.md](SECURITY.md). To change something, read [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT, see [LICENSE](LICENSE). The fonts, icons and colours from others are listed in [NOTICES](NOTICES).
