# Contributing

Open an issue before a large change, so we can agree on it first. Small fixes can go straight to a pull request.

## Set up

You need JDK 17 and the Android SDK with platform 36. Set `JAVA_HOME` and `ANDROID_HOME`, then run:

```sh
./check.sh
```

It runs everything a pull request is checked with.

## Rules

- Colours come from `palette`, sizes from `Tokens`. To change one, edit the files in `tokens/` and run `./gradlew :tilework:generateTokens`.
- Text that a component shows by itself is a field of `Strings`.
- A new component has a page in `gallery`, and an example with a preview in `tilework/src/samples` that its documentation links to with `@sample`. Tests fail without them.
- After a wanted change of the public API, run `./gradlew :tilework:apiDump` and commit `tilework/api/tilework.api`.
- When a component looks different, run `./gradlew :gallery:recordRoborazziDebug` and commit the pictures.
- `./gradlew detekt -Pformat` fixes the formatting.
- Add a line to `CHANGELOG.md` under "Unreleased". Start it with "Breaking:" when apps have to change their code.
- Use invented names in samples and tests.

## Commits

One change in each commit, with a subject of 50 characters or fewer that says what it does: "Add a hint to Select".

## Release

1. Set the version in `gradle.properties`, give the part in `CHANGELOG.md` that number and date, and commit.
2. Push a tag with the same number, such as `v0.1.0`. The release workflow makes the GitHub release.
3. It also uploads to Maven Central when the repository has the secrets `CENTRAL_TOKEN` (the user token as base64 of `name:password`), `SIGNING_KEY` and `SIGNING_PASSWORD`. The upload then waits in the Central Portal until you publish it.
