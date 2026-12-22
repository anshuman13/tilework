# tilework-compose

Calm phone components for Jetpack Compose (Kotlin). It started as the design system of the app AgentView and is meant for any app, so nothing here knows AgentView.

- Components, tokens and charts only. No network, storage, chat, session, account or server code.
- Text a component shows by itself (Cancel, Close, Search) comes from one `Strings` value with English defaults.
- An icon button cannot be made without a label. Colours come from the theme, sizes from the tokens; no typed values in components.
- `tokens/colours.json` is the same file in tilework-gpui and tilework-compose. Change it in tilework-gpui, copy it here or there, and run the generator in both.
- Every public component has a page in the gallery with its states; a test fails when one is missing.
- Fonts and icons are shipped only with their licence in `NOTICES`.
- Commits: one change each, imperative subject of 50 characters or fewer, no body, no trailers.
- Invented names only in samples and docs. No company names, people, private addresses or work data.
- A version is `0.x`; a breaking change raises the middle number and has a line starting with "Breaking:" in `CHANGELOG.md`.
- Check: `./check.sh`
