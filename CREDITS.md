# Credits

## Themes

The theme add-ons are the **colour schemes** of these Spicetify themes, converted to Rustify's
theme format by `tools/build_index.py`. Only colours are used: no CSS, JavaScript, images or
other files. Each theme's licence is kept next to its `color.ini` in `themes/`.

| Theme | Source | Licence | Schemes | Commit |
|---|---|---|---|---|
| Comfy | [Comfy-Themes/Spicetify](https://github.com/Comfy-Themes/Spicetify) | WTFPL | 25 | `0fd1d38` |
| Bloom | [nimsandu/spicetify-bloom](https://github.com/nimsandu/spicetify-bloom) | MIT | 8 | `654cfed` |
| Catppuccin | [catppuccin/spicetify](https://github.com/catppuccin/spicetify) | MIT | 4 | `1ec645c` |
| Fluent | [williamckha/spicetify-fluent](https://github.com/williamckha/spicetify-fluent) | MIT | 3 | `64b946a` |
| Nord | [Tetrax-10/Nord-Spotify](https://github.com/Tetrax-10/Nord-Spotify) | MIT | 1 | `2dbfc7d` |
| Omni | [getomni/spicetify](https://github.com/getomni/spicetify) | MIT | 1 | `253ae45` |
| Pioneer VFD | [adainstarks/PioneerVFD](https://github.com/adainstarks/PioneerVFD) | MIT | 1 | `5cdd3f5` |
| ShadeX | [sanoojes/Spicetify-ShadeX](https://github.com/sanoojes/Spicetify-ShadeX) | MIT | 13 | `07df9ac` |
| Ambient Glass | [eroxmerox/AmbientGlass](https://github.com/eroxmerox/AmbientGlass) | MIT | 1 | `0f5a48e` |
| Colorful | [sanoojes/spicetify-colorful](https://github.com/sanoojes/spicetify-colorful) | MIT | 37 | `48364ea` |
| Pocket | [AroLucy/Pocket](https://github.com/AroLucy/Pocket) | Unlicense | 6 | `a5c3b2a` |
| Retroblur | [Motschen/Retroblur](https://github.com/Motschen/Retroblur) | MIT | 6 | `0a7b02b` |
| Mirage | [Passimoritz/spicetify-mirage](https://github.com/Passimoritz/spicetify-mirage) | MIT | 6 | `9201268` |
| Sweet Pastel | [sweetpastel/spotify](https://github.com/sweetpastel/spotify) | MIT | 1 | `7efb73e` |
| Cleanest | [Alex-Scuf/Cleanest](https://github.com/Alex-Scuf/Cleanest) | MIT | 1 | `00037e6` |
| Jasmine | [axieum/jasmine-spicetify-theme](https://github.com/axieum/jasmine-spicetify-theme) | MIT | 2 | `6238042` |
| Dracula | [m0squdev/spicetify-dracula-theme](https://github.com/m0squdev/spicetify-dracula-theme) | MIT | 1 | `160c99a` |
| Sequoia | [Sequoia-Theme/spicetify](https://github.com/Sequoia-Theme/spicetify) | MIT | 6 | `3794699` |
| Winter | [S0D1UM666/spicetify-winter-theme](https://github.com/S0D1UM666/spicetify-winter-theme) | MIT | 1 | `b60097a` |
| Better | [daksh2k/Spicetify-stuff](https://github.com/daksh2k/Spicetify-stuff) | MIT | 11 | `c53c30a` |
| mcloud | [mcloudHQ/mcloud](https://github.com/mcloudHQ/mcloud) | MIT | 1 | `0787b5d` |
| Yozakura | [shunsui18/yozakura-spicetify](https://github.com/shunsui18/yozakura-spicetify) | MIT | 32 | `09b4ab9` |
| Graphite | [negahs420/graphite-spicetify-theme](https://github.com/negahs420/graphite-spicetify-theme) | MIT | 3 | `a07ff84` |

Thank you to all of these authors. If you made one of these themes and would rather it
wasn't listed, open an issue and it will be removed.

Not included, because their colours come from CSS rather than `color.ini`: Dynamic,
Dribbblish Dynamic, Appletify, SpicetifyCat, Spotify Spice and Throwback. Themes without a
licence, or under GPL/AGPL (Lucid, Hazy, Glowify, Liquify and others), are left out on purpose.

## Plugins

The plugins are written from scratch in Rust for Rustify's plugin API. No Spicetify code is
used. Some follow ideas from well-known Spicetify extensions:

| Plugin | Idea from |
|---|---|
| Better Shuffle | [Shuffle+](https://github.com/daksh2k/Spicetify-stuff) by daksh2k |
| Intro & Outro Skip | Spicetify skip-intro and skip-after-timestamp extensions |
| Bookmarks | Bookmark, bundled with [Spicetify](https://github.com/spicetify/cli) |
| Listening Stats | [Spicetify Stats](https://github.com/harbassan/spicetify-apps) |
| Skip Learner | Trash Bin, bundled with Spicetify |
| Music Only | [Hide Podcasts](https://github.com/theRealPadster/spicetify-hide-podcasts) |
