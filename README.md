# TagTiger

Cross-platform MP4/M4V metadata tagger. Looks up movie **and TV episode**
metadata and posters from TMDB and writes Apple/iTunes-style atoms directly into
the file — title, release date, short/long description, genres, content rating,
media kind, HD/4K definition, studio, the `iTunMOVI` cast/director/producer/
screenwriter plist, cover art, and TV atoms (show name, network, season,
episode, and episode ID).

For TV, Plex-style episode filenames (`Show - S01E02 - Title.mp4`) are parsed
into show/season/episode, and you can search a show's episodes by title to get
a Show → Season → Episode result tree.

Written in Rust. No external command-line tools are required at runtime — MP4
atom writing is done in-process via the pure-Rust `mp4ameta` crate. It ships as native binaries for Linux (x86-64 and ARM64), macOS (Apple Silicon only), and Windows (x86-64 and ARM64), without external runtime tagging tools.

The desktop GUI is a full metadata editor: search TMDB, pick from a poster grid,
edit every field (with per-field locks, undo/redo, and paste/drop of custom
poster art), choose the video definition, and toggle a **fast-start**
(web-optimized) layout on save.

## Workspace layout

```
core/   library — domain model, MP4 atom tagging, providers, naming, artwork
cli/    thin command-line frontend (binary: tagtiger)
gui/    Slint desktop app (binary: tagtiger-gui): metadata editor + poster grid
launch/ macOS launcher shim for Finder/Open With and dock-launch file handling
```

The design keeps concerns decoupled:

- `providers/` (TMDB, and future OMDb/TVDB) produce a provider-agnostic
  `MediaMetadata`.
- `tag/` is the only module that knows atom codes; it maps `MediaMetadata` onto
  MP4 atoms.
- `naming/` parses Plex-style filenames into search queries.
- The CLI and GUI are thin frontends over `core`.

## Building

Requires Rust **1.75 or newer** (stable).

```sh
cargo build --release            # builds all crates
cargo run -p tagtiger-cli -- --help
cargo run -p tagtiger-gui        # launch the GUI
```

### Linux build dependencies (GUI)

The Slint GUI (default winit + femtovg/OpenGL backend) needs these system
libraries at build and run time:

```sh
sudo apt-get install -y build-essential libfontconfig-dev \
  libx11-xcb1 libx11-dev libxcb1-dev libxkbcommon0 libxkbcommon-dev \
  libgl1-mesa-dev
```

On Wayland-only systems you may also want `libwayland-dev`; on X11, the `libxcb`
packages above cover it.

## Usage (CLI)

Set a TMDB credential first using a **v4 read access token** (Bearer):

```sh
export TMDB_BEARER_TOKEN=your_v4_read_access_token
```

TMDb calls use v3 REST endpoints; the API
Read Access Token is sent as a Bearer token and works with those endpoints.

```sh
tagtiger search  "The Matrix (1999).mp4"      # parse name + list TMDB matches
tagtiger search  "Breaking Bad" "Pilot"        # find episodes titled "Pilot" (Show > Season > Episode)
tagtiger inspect movie.m4v                     # show existing tags (all fields)
tagtiger tag     "The Matrix (1999).mp4" --id 603   # fetch + write tags (+poster)
tagtiger tag     movie.m4v --id 603 --no-artwork       # write metadata only
tagtiger tag     "Breaking Bad - S01E02.mp4" --id 1396 --tv  # write TV episode atoms
```

`search` takes either one filename (parsed as a movie or, for Plex-style
`SxxEyy` names, a TV episode) or two strings — a TV show name and an episode
title — to list matching episodes as a Show → Season → Episode tree. Pass
`--tv` to `tag` to write TV episode atoms; the season/episode are read from the
Plex-style filename so the specific episode's title, air date, and stills are
fetched.

`inspect` prints the full set of tags read back from the file — title, release
date, media kind, definition, rating, genres, studio, directors, cast,
producers, screenwriters, summary, long description, whether cover art is
present, and — for TV episodes — the show name, episode ID, season, episode,
and network. `tag` preserves the file's existing fast-start layout.
Definition atom is deduced from the video track's dimensions.

## Usage (GUI)

```sh
cargo run -p tagtiger-gui          # or run the packaged binary
```

The GUI is a full editor. Set a TMDb API Read Access Token in **Settings**
if you do not want to use environment variables; the saved token takes precedence
over `TMDB_BEARER_TOKEN`. Open an MP4/M4V (File ▸ Open…, an "Open With" launch,
or — on macOS — by dropping a file onto the window or dock icon), search TMDB,
and pick a poster from the grid. Every field is editable with a per-field
**Lock** (locked fields aren't overwritten when you select a different match),
and edits support **undo/redo**. Poster art can be selected, copied/cut, and
replaced by pasting an image (Edit ▸ Paste) or, on macOS, by dropping an image
file onto the window; a **Fast-start** checkbox controls whether the file is
saved web-optimized (`moov` before `mdat`) or with `moov` last. The
window/dock/taskbar icon and, on macOS/Windows, the executable and installer
icons are bundled.

For TV, open a Plex-style episode file (`Show - S01E02 - Title.mp4`) or type a
show name and episode title into the search box; matches are shown as a
**Show → Season → Episode** tree, and picking an episode fills in the show name,
network, season, episode, and episode ID alongside the episode's own title, air
date, summary, and stills.

> [!NOTE]
> Dragging files from the file manager onto the
> window is supported on **macOS** only. On Windows and Linux, receiving OS file
> drops is not yet available in the Slint GUI toolkit (pending upstream support
> in winit); use File ▸ Open…, the "Open file…" button, an "Open With" launch,
> the command line, or Edit ▸ Paste for poster art.

### License

TagTiger is donationware. Enter a license key via **Help ▸ License Key…** (email + key); it's validated and saved to `~/.config/glowingcat/tagtiger-settings.json`. A valid license
suppresses the startup splash and shows a thank-you in **Help ▸ About**.
Unlicensed use shows the splash on startup and again every 5 tag-write
operations.

## Metadata written

| Field         | Atom / location                              |
|---------------|----------------------------------------------|
| Title         | `©nam`                                        |
| Release date  | `©day`                                        |
| Description   | `desc` (short) + `ldes` (long)                |
| Genres        | `©gen`                                        |
| Content rating| `iTunEXTC` (e.g. `mpaa|PG-13|300|`)           |
| Media kind    | `stik` (Movie=9 / TV Show=10)                 |
| Definition    | `hdvd` (SD=0 / 720p=1 / 1080p=2 / 4K=3)       |
| Studio        | `©pub` and `iTunMOVI` `studio`                |
| Cast/crew     | `iTunMOVI` plist inside `----`/`com.apple.iTunes` (cast, directors, producers, screenwriters) |
| Poster        | `covr` (JPEG/PNG)                             |
| TV show       | `tvsh` (show), `tvnn` (network), `tvsn` (season), `tves` (episode), `tven` (episode ID) |

## Platform support & packaging

CI builds five targets and publishes them on tagged releases (`X.Y.Z`):

| OS      | x86-64                        | ARM64                          |
|---------|-------------------------------|--------------------------------|
| Linux   | `x86_64-unknown-linux-gnu`    | `aarch64-unknown-linux-gnu`    |
| macOS   | Not built/supported           | `aarch64-apple-darwin`         |
| Windows | `x64-Setup`      | `arm64-Setup`      |

Linux releases include `.deb` and `.rpm` packages.
A single Linux binary per architecture runs on both Debian and Red Hat
distributions; the `-gnu` builds are produced on an older Ubuntu image to keep
the glibc requirement low. macOS ships a notarized `.dmg` containing the
`TagTiger.app` (with the `tagtiger` CLI inside it at
`Contents/MacOS/tagtiger-cli`). To put the CLI on your PATH, launch the app and
choose **Help ▸ Install Command-Line Tool…**, which symlinks
`/usr/local/bin/tagtiger` to the notarized binary inside the app (prompting for
admin rights only if `/usr/local/bin` isn't writable). A loose installer script
is intentionally not shipped — a standalone `.command` can't be notarized, so
Gatekeeper hard-blocks it on download. Windows ships a signed Inno Setup
installer (`TagTiger-<arch>-Setup.exe`) that lets you install the GUI, the
`tagtiger` CLI, or both — creating Start Menu/desktop shortcuts, registering
`.mp4`/`.m4v` in "Open with", and optionally adding the CLI to your PATH. Loose
macOS binaries are intentionally not published — Gatekeeper quarantines them, so
everything ships inside the notarized `.dmg`.

Releases are cut from the **Release** workflow, which calls GlowingCatRustKit's
shared release workflow: run it manually with a version (the tag is created and
pushed for you), or push an `X.Y.Z` tag directly. Ticking "Dry run" builds and
packages everything without committing, tagging or publishing. App names and
IDs come from `[package.metadata.glowingcat]` in `gui/Cargo.toml`, and the
`.app` + `.dmg` are built by the kit's `packaging/macos_bundle.sh`.

### Code signing

Code signing is wired into the release workflow and activates when the relevant
secrets are configured (builds are produced unsigned otherwise):

- **macOS** — the `.app` and `.dmg` are codesigned with a Developer ID
  Application certificate (hardened runtime + the kit's default entitlements),
  then notarized with `notarytool` and stapled. Secrets: `APPLE_CERTIFICATE_BASE64`,
  `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_API_KEY`,
  `APPLE_API_KEY_ID`, `APPLE_API_ISSUER`.
- **Windows** — the executables are signed via Azure Trusted Signing. Secrets:
  `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`,
  `AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT_NAME`,
  `AZURE_SIGNING_CERTIFICATE_PROFILE_NAME`.

The GUI's license salt lives in the git-ignored `gui/src/license.rs`; CI
generates it from the `LICENSE_SALT` secret when the file is absent.

## License

GNU General Public License v3.0 or later (GPL-3.0-or-later). See [LICENSE](LICENSE).
