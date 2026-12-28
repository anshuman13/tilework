# Contributing

Bug reports and small fixes are welcome. Open an issue before a new component or a change of the look, so that no work is
wasted.

## Working on it

`rust-toolchain.toml` names the compiler, and rustup installs it. On macOS, GPUI also needs Xcode.

```sh
cargo run --example gallery   # every component
cargo run --example gallery -- --docs button   # the code, API and pictures of its page
cargo run --example gallery -- --window button shots   # each tab of its page, drawn into the folder shots
cargo run --example gallery -- --samples rose button shots   # each sample of the page in one theme
cargo run --example gallery -- --narrow button shots   # the same from top to foot, as wide as in the smallest window
./check.sh                    # what a pull request has to pass
```

`./check.sh` also uses [cargo-deny](https://embarkstudios.github.io/cargo-deny/) and [Bun](https://bun.sh) if you have them.

## Pages of the components

Each component has a page in `docs/components`, and `index.json` holds their order. Write the text there. The samples are in
`examples/gallery/components`, and the command above draws their pictures and copies their code between the
`<!-- code: name -->` and `<!-- end -->` of the page. Put a `### Name` and one short text over each picture of a
variant or a state. The tables under `<!-- api -->`, one for each type, come from the documentation of the names in the page's
front matter. Its `also` line has what other design systems call the part, so that people find the page by it, and
`related` has the pages it links to at the end of Guidelines or, without them, of Overview. A sample is as wide as the page, or
in the middle with `Sample::centred` or, for a field, `Sample::narrow`. A test says when a page is too long or its parts are out
of order. Look at the pictures before you commit them.

The pages in `docs/foundations` and `docs/patterns` work the same way, without an API. A new component follows the
[design principles](docs/foundations/principles.md).

## Rules

- The library knows no app: no network, storage or accounts.
- Colours come from the theme and sizes from `tokens`. The words a component shows by itself come from `Strings`.
- An icon button has a label.
- A public item has documentation, and a component has an example in it and a page in the gallery. Tests check most of this.
- What a theme can change in the size or look of a part is a value of `tokens/shapes.json`, with one default for all themes.
- To change a colour or a shared size, edit `tokens/colours.json` or `tokens/sizes.json` and run `bun tokens/generate.ts`. The phone library has the same files, so run its generator too.
- A font or icon from elsewhere needs a line in `NOTICES`.
- One change per commit, with an imperative subject of 50 characters or fewer.
- A change that others will notice has a line in `CHANGELOG.md`.

## Making a version

Work goes on `dev` and is merged to `main` with a pull request when the checks pass. GitHub refuses a push to `main`.
After the merge, bring `dev` up to `main`. An app can follow `main` between releases. Make a release only for a large set
of fixes or features.

1. Raise `version` in `Cargo.toml` and drop `-dev`. A breaking change raises the middle number, everything else the last one.
2. In `CHANGELOG.md`, put what is under "Unreleased" under the new version with its date.
3. Run `./check.sh`, commit, push `dev` and merge it to `main` with a pull request. Bring `dev` up to `main`, then run `./release.sh gpui` in the root folder, which checks, tags and makes the GitHub release.
4. On `dev`, set the next version with `-dev`.

The crate is not on crates.io. To publish it, the owner removes `publish = false` from `Cargo.toml` and runs
`cargo publish --locked` after the release.
