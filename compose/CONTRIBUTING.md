# Contributing

Open an issue before a large change, so we can agree on it first. Small fixes can go straight to a pull request.

## Set up

You need JDK 17, the Android SDK with platform 36 and [Bun](https://bun.sh) 1.4. On Linux you also need Chrome. Set `JAVA_HOME` and `ANDROID_HOME`, then run:

```sh
./check.sh
```

It runs everything a pull request is checked with.

## Rules

- Colours come from `palette`, sizes from `Tokens`. To change one, edit the files in `tokens/` and run `./gradlew :tilework:generateTokens`. The desktop library has the same `colours.json` and `shared-sizes.json`, so run its generator too.
- What one theme draws differently is a value of its shape in `tokens/shapes.json`: a general name, a use and the usual value, which stays as it is, and under `themes` the value of that theme. A component reads it from `themeShape` and never asks which theme it has.
- Text that a component shows by itself is a field of `Strings`.
- A new component has a page in `gallery`, and an example with a preview in `tilework/src/samples` that its documentation links to with `@sample`. Tests fail without them.
- It also has a page in `docs/components`, listed in `index.json`. Write the text by hand, describe each parameter with `@param` in the code, and run `./gradlew :tilework:generateDocs`, which fills in the example and the API part.
- In such a page, each `###` has one paragraph, then a picture, then the code. A picture right above an example is drawn from that example, and the one under `## Example` is called `images/<page>-example-light.png`. Any other picture is named after a sample of the gallery: `images/button-variants-light.png` is the sample "Variants" on the page of `Button`. The app shows each `Part` of a sample on its own, and leaves out what stands in `DocsOnly`.
- After a wanted change of the public API, run `./gradlew :tilework:apiDump` and commit `tilework/api/tilework.api`.
- When a component looks different, run `./gradlew :gallery:recordRoborazziDebug` and commit the pictures.
- `./gradlew detekt -Pformat` fixes the formatting.
- Add a line to `CHANGELOG.md` under "Unreleased". Start it with "Breaking:" when apps have to change their code.
- Use invented names in samples and tests.

## The site

The pages in `docs` are also a site, made with Bun and no packages.

```sh
bun site/build.ts
bun --watch site/serve.ts
```

The first writes all pages to `site/build` and fails on a broken link. The second shows the site on port 4178 (set `PORT` for another) and reads `docs` again each time you load a page.

The Overview tab of a component comes from its page in `docs/components`:

- The large picture is the one of the example.
- Each `###` under Variants with a picture is a card, with the first sentence without code under it. Everything else there goes to the Code tab.
- "Use something else" has the first four lines of "When not to use" that link to another component.

The Foundations pages take their Guidelines tab from `docs/foundations.md` and their colours and sizes from `tokens`. What stands under "In code" there goes to the Code tab. Their Overview tabs are in `site/foundations.ts`. Start is "Use it" in `README.md`, and the table in `docs/components.md` is what the search shows before you type.

`bun test site` builds the site and checks that it stays calm. An Overview tab has one title, one line under it, one large picture, at most three sections and at most 120 words. It has no table, bullets, code names or colour values. No sentence stands on two tabs, and every page fits a screen 360px wide. The rules are in `site/calm.ts`.

A new component needs a small drawing in `site/thumbs.ts`. The build fails without it.

## Commits

One change in each commit, with a subject of 50 characters or fewer that says what it does: "Add a hint to Select".

## Release

Work goes on `dev` and is merged to `main` with a pull request when the checks pass. GitHub refuses a push to `main`. After the merge, bring `dev` up to `main`. An app can follow `main` between releases. Make a release only for a large set of fixes or features.

1. Set the version in `gradle.properties` without `-dev`, give the part in `CHANGELOG.md` that number and date, and commit.
2. Push `dev`, merge it to `main` with a pull request and bring `dev` up to `main`. Then run `./release.sh compose` in the root folder. It checks, tags and makes the GitHub release.
3. It also uploads to Maven Central when the environment has `CENTRAL_TOKEN` (the user token as base64 of `name:password`), `SIGNING_KEY` and `SIGNING_PASSWORD`. The upload then waits in the Central Portal until you publish it.
4. On `dev`, set the next version with `-dev`.
