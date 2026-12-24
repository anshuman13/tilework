# Tilework

One design system with two libraries: desktop components in Rust for [GPUI](https://www.gpui.rs), and phone components in Kotlin for Jetpack Compose. Both use the same colours, sizes and component names, in light and dark.

**[Read the docs](https://anshuman13.github.io/tilework/)**

![The gallery of the desktop library, with a list of components at the left and the page of the button at the right](gpui/docs/gallery.png)

| Folder | What it is |
| --- | --- |
| [gpui](gpui/README.md) | The desktop library, `tilework-gpui` |
| [compose](compose/README.md) | The phone library, `tilework-compose` |
| [tokens](tokens) | The colours and sizes both libraries are built from |
| [site](site/README.md) | The docs site, made from the pages of both libraries |

## Work on it

```sh
./check.sh          # everything; add site, gpui or compose for one part
./format.sh         # formats the site, the Rust and the Kotlin
bun run site        # the docs site on this computer
./publish.sh        # puts the docs site online
```

The checks do not run on GitHub, so run `./check.sh` before you push. The site needs [Bun](https://bun.sh). For the libraries, see [gpui/CONTRIBUTING.md](gpui/CONTRIBUTING.md) and [compose/CONTRIBUTING.md](compose/CONTRIBUTING.md).

Both libraries are at `0.x`, so a new version can still change what your code calls. The changelogs mark those changes with "Breaking:".

## Licence

[MIT](LICENSE). Fonts and icons from others keep their own licences, listed in [gpui/NOTICES](gpui/NOTICES) and [compose/NOTICES](compose/NOTICES).
