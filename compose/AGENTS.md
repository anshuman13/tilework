# tilework-compose

Phone components for Jetpack Compose (Kotlin). They are meant for any app: nothing in this repo names, describes or depends on another project. Only `NOTICES` does, for the licences of what is shipped.

- Components, tokens and charts only. No network, storage, chat, session, account or server code.
- Text a component shows by itself (Cancel, Close, Search) comes from one `Strings` value with English defaults.
- An icon button cannot be made without a label. Colours come from the theme, sizes from the tokens; no typed values in components. A look that only one theme has is a value in `tokens/shapes.json`, never a change of the component for all themes.
- `tokens/colours.json` is a link to the one file of both libraries, `tokens/colours.json` at the root of the repo. After a change run the generator of each: `./gradlew generateTokens` in `compose`, `bun tokens/generate.ts` in `gpui`.
- Every public component has a page in the gallery with its states; a test fails when one is missing.
- Fonts and icons are shipped only with their licence in `NOTICES`.
- Commits: one change each, imperative subject of 50 characters or fewer, no body, no trailers.
- Invented names only in samples and docs. No company names, people, private addresses or work data.
- Work on the `dev` branch and merge it to `main` with a pull request when the checks pass. Never push to `main`; GitHub refuses it. Between releases the version ends in `-dev`. Release only for a large set of fixes or features, not for each change.
- A version is `0.x`; a breaking change raises the middle number and has a line starting with "Breaking:" in `CHANGELOG.md`.
- Check: `./check.sh`
