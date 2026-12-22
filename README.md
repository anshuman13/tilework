# Tilework for Compose

![License: MIT](https://img.shields.io/badge/license-MIT-blue)
![Android 8.0 or later](https://img.shields.io/badge/minSdk-26-green)

Calm phone components for Jetpack Compose: controls, fields, lists, sheets, charts and Markdown, in a light and a dark theme that take your own accent colour.

![Controls in the light theme](gallery/pictures/controls-light.png)

## Use it

The library is not on Maven Central yet. Build it into a local folder:

```sh
./gradlew :tilework:publish
```

Then add that folder, `build/maven`, to the repositories in the `settings.gradle.kts` of your app, and the library to its dependencies:

```kotlin
maven("path/to/tilework-compose/build/maven")
```

```kotlin
implementation("io.github.anshuman13.tilework:tilework:0.1.0")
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

## Look around

- `gallery` is an app with a page for every component; its pictures are in `gallery/pictures`.
- `sample` is a small notes app that uses the published library.
- `./gradlew :tilework:dokkaGenerate` writes the documentation, with an example for each component, to `tilework/build/dokka/html`.
- [docs/coverage.md](docs/coverage.md) compares the components with Material 3 and shadcn/ui.

## Versions and support

Versions are `0.x` for now. A change that breaks your code raises the middle number and has a line starting with "Breaking:" in [CHANGELOG.md](CHANGELOG.md). Only the newest version gets fixes.

The library needs Android 8.0 (API 26) or later and is built with Kotlin 2.4 and the Compose BOM 2026.03.01.

## Help

Questions and bugs go to the issues, security problems to [SECURITY.md](SECURITY.md). To change something, read [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT, see [LICENSE](LICENSE). The fonts, icons and colours from others are listed in [NOTICES](NOTICES).
