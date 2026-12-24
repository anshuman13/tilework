# The docs site

One site for both libraries. It reads the Markdown, pictures and tokens of `gpui`, `compose` and `tokens` as it builds, so change a text there and not here. Only the guides in `site/guides` belong to the site.

```sh
bun site/serve.ts                  # http://127.0.0.1:4178, reads everything again for each page
bun site/build.ts                  # writes site/build and stops at a broken link or a missing picture
BASE=/tilework bun site/build.ts   # for GitHub Pages, where the site stands in a folder
./check.sh site                    # lint, format, tests and links
./publish.sh                       # checks the site and puts it online
./format.sh                        # formats the site and both libraries
```

It needs [Bun](https://bun.sh). The only package is Biome, which lints and formats. If `PORT` is set, `serve.ts` takes that port.
