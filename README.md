# Rustify Marketplace

Themes, lyrics styles and plugins for [Rustify](https://github.com/gravy77/rustify), the
native Spotify client written in Rust.

**In Rustify, click Marketplace in the sidebar.** Everything here shows up there with an
**Install** button. To use it from another build, paste this URL on the Marketplace tab:

```
https://raw.githubusercontent.com/gravy77/rustify-marketplace/HEAD/index.json
```

## What's in it

### Plugins

All plugins run in Rustify's WebAssembly sandbox: no internet, no files, only the playback
events Rustify sends them. Rustify checks each download against the SHA-256 in `index.json`.

| Plugin | What it does |
|---|---|
| **Better Shuffle** | No song again within your last 50 (adjustable), no artist twice in a row. Albums play through normally, and a song you pick again right after a skip is kept. |
| **Intro & Outro Skip** | Start songs 5 to 30 s in, move on before the outro, or sample 15 to 60 s of each song to scan a playlist. |
| **Bookmarks** | Save the exact moment in a song and jump back to it later. Up to 30, kept between sessions. |
| **Repeat Count** | Play the current song 2, 3 or 5 times, then carry on with the queue. |
| **Listening Stats** | All-time listening time, plays, top artists and top songs, stored on your PC. |
| **Skip Learner** | Learns the songs you keep skipping early and skips them for you. A full listen forgives a song. |
| **Music Only** | Skips podcast episodes, tracks under a minute and, optionally, skits and interludes. |
| **Focus Timer** | Pomodoro in the player: music during focus, paused for breaks (25/5, 50/10 or 15/3). |

Rustify plugins can't reorder Spotify's queue, so Better Shuffle works by skipping past bad
picks. Turn on Shuffle in the player as well.

### Themes

**171 colour schemes** from 23 community Spicetify themes, among them Catppuccin, Comfy,
Bloom, Fluent, Dracula, Nord, ShadeX, Colorful, Yozakura and Sequoia. See
[CREDITS.md](CREDITS.md) for every source and licence.

Spicetify extensions are JavaScript for Spotify's web-based app, so they can't run in Rustify.
The plugins above are native Rust versions of the most useful ideas.

### Lyrics styles

Cinema, Neon, Compact, Readable and Spotlight.

## Layout

| Path | What's there |
|---|---|
| `index.json` | The marketplace Rustify loads. Generated, don't edit by hand. |
| `plugins/` | Plugin source (Rust), `catalog.json` with names and descriptions |
| `wasm/` | Built plugin modules |
| `themes/` | Spicetify `color.ini` files with their licences, and `sources.json` |
| `lyrics/styles.json` | Lyrics styles |
| `tools/build_index.py` | Builds `index.json` |

## Adding or changing something

```
cd plugins
cargo test                                            # plugin logic, runs natively
cargo build --release --target wasm32-unknown-unknown
cd ..
python3 tools/build_index.py                          # copies wasm/, rewrites index.json
```

- **A plugin:** add a crate under `plugins/` (copy one; the `kit` crate has the helpers),
  list it in `plugins/Cargo.toml` and `plugins/catalog.json`. The plugin API is described in
  Rustify's [PLUGINS.md](https://github.com/gravy77/rustify/blob/main/PLUGINS.md).
- **A theme:** only themes under a permissive licence (MIT, BSD, Apache, Unlicense, WTFPL).
  Put its `color.ini` and licence in `themes/<owner>__<repo>/` and add it to
  `themes/sources.json`.
- **A lyrics style:** add it to `lyrics/styles.json`.

CI checks that the plugins build and pass their tests, and that `index.json` matches
the sources and the modules in `wasm/`.

## Licence

MIT for the plugins, tools and lyrics styles; see [LICENSE](LICENSE). Each theme keeps its
own licence; see [CREDITS.md](CREDITS.md).
