<div style="float: left;margin-right:10pt;">

![](assets/app_icon_256.png){width=256}

</div>

# TagTiger User Guide

**Version 1.3.1**

TagTiger is a cross-platform metadata tagger for MP4 and M4V video files on Linux, macOS, and Windows. It looks up movie and TV-episode information and poster art on TMDB (The Movie Database) and writes it straight into your video file as Apple/iTunes-style tags, so apps such as Apple TV, Infuse, Plex, and iTunes-compatible players show the right title, description, cast, rating, and cover. You can review and edit every field before anything is written.

---

<div style="clear: left;">

## Table of Contents

- [Getting Started](#getting-started)
- [The Main Window](#the-main-window)
- [Menus](#menus)
- [Features](#features)
  - [Opening a File](#opening-a-file)
  - [Searching for a Movie](#searching-for-a-movie)
  - [Searching for a TV Episode](#searching-for-a-tv-episode)
  - [Choosing a Match](#choosing-a-match)
  - [Editing Fields](#editing-fields)
  - [Field Locks](#field-locks)
  - [Video Kind, Definition, and Rating](#video-kind-definition-and-rating)
  - [Posters](#posters)
  - [Undo and Redo](#undo-and-redo)
  - [Fast-start (Web-Optimized Layout)](#fast-start-web-optimized-layout)
  - [Writing Tags](#writing-tags)
  - [Settings](#settings)
  - [Filename Conventions](#filename-conventions)
  - [Metadata Written to the File](#metadata-written-to-the-file)
  - [Keyboard Shortcuts](#keyboard-shortcuts)
  - [The Command-Line Tool](#the-command-line-tool)
- [AI Assistant](#ai-assistant)
- [File Locations](#file-locations)
- [Platform Support](#platform-support)
- [Troubleshooting](#troubleshooting)
- [License Key](#license-key)
- [License](#license)

</div>

---

## Getting Started

### What You Need

- An **MP4 or M4V** video file (`.mp4` or `.m4v`). TagTiger does not tag other containers such as MKV or AVI.
- A free **TMDB API Read Access Token** (a "v4 read access token"). TagTiger uses TMDB to find titles, cast, descriptions, and posters. See [Getting a TMDB Token](#getting-a-tmdb-token).
- An internet connection while searching. Reading and editing tags that are already in a file works offline.

### Installing

| Platform | How to install |
|----------|----------------|
| **macOS** (Apple Silicon) | Open the downloaded `.dmg` and drag **TagTiger** into your **Applications** folder. The app is signed and notarized. |
| **Windows** (x64 or ARM64) | Run `TagTiger-<arch>-Setup.exe`. The installer lets you install the GUI, the command-line tool, or both. It can create Start Menu and desktop shortcuts, register TagTiger in **Open with** for `.mp4` and `.m4v` files, and add the command-line tool to your PATH. |
| **Linux** (x64 or ARM64) | Install the `.deb` (Debian, Ubuntu) or `.rpm` (Fedora, Red Hat, SUSE) package. TagTiger then appears in your desktop's application menu under Audio/Video. |

### Getting a TMDB Token

1. Create a free account at [themoviedb.org](https://www.themoviedb.org) and open **Settings > API** (direct link: <https://www.themoviedb.org/settings/api>).
2. Request an API key (the personal/non-commercial option is enough).
3. Copy the **API Read Access Token**. It is the long token, not the shorter "API Key".
4. In TagTiger open **Settings** (see [Settings](#settings)), paste the token into **TMDB Bearer Token**, and click **Save**.

The Settings dialog also has a link, **To get a TMDB API Read Access Token…**, that opens the TMDB page for you.

If you do not want to store the token in TagTiger, you can set the environment variable `TMDB_BEARER_TOKEN` instead (see [Settings](#settings) for the precedence rules).

### Your First Tag in Five Steps

1. Launch TagTiger. The window shows **Open a file to begin.**
2. Choose **File > Open…** (or click the folder button, or drop a file on the window on macOS) and pick an `.mp4` or `.m4v` file.
3. The fields fill in with whatever tags the file already has. Type or correct the **Title** and click the magnifying-glass button beside it (or press **Enter** in the field). A list of movie matches appears on the right.
4. Click the correct match. TagTiger fills in the description, cast, genres, rating, and the rest. Click one of the **Poster choices (TMDB)** to use it as the cover.
5. Choose **File > Write Tags** (or click the disk button). The tags are written into the file and an **Update complete** message appears.

![TagTiger on first launch with no file open](assets/first_launch.png)

*Screenshot setup: launch TagTiger with a TMDB token saved in Settings (use a throw-away token on a demo account, or blank it out before capturing) and no file open. The window reads "Open a file to begin."*

---

## The Main Window

The window has three areas: a **toolbar and status line** across the top, the **editor** on the left, and the **Matches** list on the right. A draggable divider between the editor and the Matches list lets you change how wide each side is.

![Main window with a movie loaded, a match selected, and a poster chosen](assets/main_window.png)

*Screenshot setup: open a short sample movie file named like `Night of the Living Dead (1968).mp4`, search for the title, pick a match, and pick a poster, so that every area contains data. A small test clip is fine (see [Sample Files for Screenshots](#sample-files-for-screenshots)).*

### Toolbar and Status Line

| Item | What it does |
|------|--------------|
| **Open File** button (folder icon) | Same as **File > Open…**. Disabled while a save is running. |
| **Write Tags** button (disk icon) | Same as **File > Write Tags**. Disabled until a file is open, and while a save is running. |
| Status text | Shows what TagTiger is doing or the result of the last action, for example *Opening file…*, *Searching for movie “…”…*, *3 match(es).*, *Details loaded. Edit fields and pick a poster.*, *Saved: name.mp4*, or *Error: …*. |
| Progress bar | While a save has to rewrite the file, the status line becomes **Saving — Copying…** or **Saving — Optimizing layout…**, with a thin progress bar and a caption showing how much of the file (in MiB) is done. |

### The Editor (Left Side)

The editor appears once a file is open. It has a **Fields** column on the left and the current **poster** on the right, with the **Poster choices (TMDB)** grid below them. The whole editor scrolls.

| Field | Notes |
|-------|-------|
| **Title** | Search button on the right. Locks available. |
| **Video Kind** | Drop-down: (none), Movie, TV Show, Music Video, Home Video, Booklet. Also holds the **Fast-start** check box. |
| **Definition** | Drop-down: (none), SD, HD 720p, HD 1080p, 4K. The detected video size (for example `1920x1080`) appears to its right. No lock. |
| **Release date (YYYY-MM-DD)** | A date in that exact format. |
| **Rating** | Drop-down of US movie and TV ratings. |
| **Genres (comma-sep)** | Comma-separated list. |
| **Directors (comma-sep)** | Multi-line box. |
| **Cast (comma-sep)** | Multi-line box. |
| **Producers (comma-sep)** | Multi-line box. |
| **Screenwriters (comma-sep)** | Multi-line box. |
| **Studio** | Single line. |
| **Summary (max 255)** | Short description. Anything past 255 characters is cut off when saved. |
| **Long Description** | Full synopsis. |
| **Show** | TV Show only. Search button on the right. |
| **Episode ID** | TV Show only. |
| **Season** | TV Show only. Search button on the right. |
| **Episode** | TV Show only. Search button on the right. |
| **TV Network** | TV Show only. |

When **Video Kind** is **TV Show**, the five TV fields (Show, Episode ID, Season, Episode, TV Network) appear at the bottom of the form. For any other kind they are hidden.

Almost every field has a **Lock** check box (see [Field Locks](#field-locks)). **Definition** is the only field without one.

### The Current Poster

To the right of the fields is the cover art that is in the file now, or that you have chosen. Under it is its size in pixels (for example `1000 x 1500`) and a **Lock** check box. If the file has no cover, the box reads **(no poster in file) paste/drop to add**.

- **Click** the poster to select it (a highlighted border appears). A selected poster can be cut, copied, or replaced with the **Edit** menu.
- **Double-click** the poster to see it enlarged. Click outside the enlarged image to close it.

### Poster Choices (TMDB)

Below the fields is a grid of poster thumbnails that TMDB offers for the selected match, each with its pixel size underneath. The grid reflows to fit the window width, and thumbnails load as you scroll to them.

- **Click** a thumbnail to download it and make it the current poster. The status line reads *Setting poster…* then *Poster set as current.*
- **Double-click** a thumbnail to see a larger version.
- For a TV episode, the first choices are landscape **episode stills**, followed by the show's portrait posters.

### Matches (Right Side)

The **Matches** list shows search results.

- After a **movie search** or a single-episode search, it is a flat list. Each row shows the title and release year. Episode rows show the episode name on a second line.
- After a **TV show, season, or episode-title search**, it is a **Show → Season → Episode tree**. Click the **▸** arrow to expand a show or season (a **…** appears while it loads) and click an episode to select it.
- Before you search it reads **No matches yet. Search a movie, or a TV show by name.**

Drag the thin divider between the editor and the Matches list to change the width of the list.

---

## Menus

TagTiger uses a native menu bar. On macOS the leftmost menu is named **TagTiger**. On Windows and Linux the menu bar is at the top of the window. On macOS, **Cmd** takes the place of **Ctrl** in every shortcut below.

### File

| Item | Shortcut | What it does |
|------|----------|--------------|
| **Open…** | Ctrl+O | Choose an `.mp4` or `.m4v` file to edit. Disabled during a save. |
| **Write Tags** | Ctrl+S | Write the current fields and poster into the file. Enabled only when a file is open and no save is running. |
| **Search TMDB** | Ctrl+F | Same as the search button beside **Title**: a movie search, or for Video Kind TV Show an episode-title search. Enabled only when a file is open. |
| **Settings…** | (macOS: Cmd+, in the TagTiger menu) | Windows and Linux only. Opens the Settings dialog. |
| **Quit** | Ctrl+Q | Windows and Linux only. |

### Edit

| Item | Shortcut | What it does |
|------|----------|--------------|
| **Undo** | Ctrl+Z | Reverses the last change. Disabled when there is nothing to undo. |
| **Redo** | Ctrl+Shift+Z | Re-applies an undone change. Disabled when there is nothing to redo. |
| **Cut** | Ctrl+X | Removes the selected current poster and copies it to the clipboard. |
| **Copy** | Ctrl+C | Copies the selected poster (the current one, or a TMDB poster selected in the grid) to the clipboard as an image. |
| **Paste** | Ctrl+V | Replaces the current poster with an image from the clipboard. |

Cut, Copy, and Paste in this menu act on **posters**. They are enabled only when a poster is selected. While you are typing in a text field, they are disabled so that Ctrl/Cmd+X, C, and V cut, copy, and paste text in that field as usual. To work on a poster, click it first.

### Help

| Item | What it does |
|------|--------------|
| **License Key…** | Opens the [License Key](#license-key) dialog. |
| **Install Command-Line Tool…** | macOS only (grayed out elsewhere). Makes the `tagtiger` command available in Terminal. See [The Command-Line Tool](#the-command-line-tool). |
| **About TagTiger** | Windows and Linux only. Shows the version, copyright, links, and (if licensed) a thank-you. |

### The TagTiger Menu (macOS)

| Item | Shortcut | What it does |
|------|----------|--------------|
| **About TagTiger** | | Shows the About dialog: name, version, copyright, a link to Glowing Cat Software, a link **Report issues on GitHub**, and a thank-you if you are licensed. |
| **Settings…** | Cmd+, | Opens the Settings dialog. |
| Services, Hide, Hide Others, Show All, **Quit TagTiger** | Cmd+Q for Quit | Standard macOS items. |

![The File, Edit, and Help menus](assets/menus.png)

*Screenshot setup: with a file open and a poster selected, open the Edit menu so that Undo/Redo and Cut/Copy/Paste are enabled. Optionally capture the File and Help menus the same way and combine them.*

---

## Features

### Opening a File

There are several ways to open a file:

- **File > Open…** (Ctrl/Cmd+O) or the folder button. The file chooser shows only `.mp4` and `.m4v` files.
- **macOS:** drag a movie from Finder onto the TagTiger window or Dock icon, or choose **Open With > TagTiger** in Finder.
- **Windows:** right-click a file, choose **Open with > TagTiger** (the installer registers it), or run `tagtiger-gui "C:\path\movie.mp4"`.
- **Linux:** choose TagTiger from the file manager's **Open With** menu (the package registers it for `video/mp4` and `video/x-m4v`), or run `tagtiger-gui /path/movie.mp4`.

> **Note:** Dragging a file from the file manager onto the window works on **macOS only**. On Windows and Linux, the toolkit TagTiger uses cannot yet receive files dropped from the operating system. Use **File > Open…**, **Open With**, or the command line instead.

When a file opens, TagTiger:

1. Reads all the tags already in the file (title, date, description, genres, rating, studio, cast and crew, cover art, and TV fields) and shows them in the editor.
2. Detects the **video size** from the video track and selects the matching **Definition** (see [Video Kind, Definition, and Rating](#video-kind-definition-and-rating)).
3. Detects whether the file is currently **fast-start** and sets the **Fast-start** check box to match.
4. If the file name looks like a TV episode (for example `Show - S01E02 - Title.mp4`), fills in **Show**, **Season**, and **Episode** from the name, but only for values that the file's own tags do not already have. Existing tag values are never overwritten.
5. Clears the undo history and any previous search results.

Opening a file does **not** search TMDB automatically. It does not change the file in any way.

### Searching for a Movie

1. Open a file. Set **Video Kind** to **Movie** (or leave it as it is, if it is not TV Show).
2. Type the movie's name in **Title**. Use just the title, such as `The Matrix`.
3. Click the magnifying-glass button beside **Title**, press **Enter** while the Title field has focus, or choose **File > Search TMDB** (Ctrl/Cmd+F).
4. The **Matches** list shows each movie with its year. The status line reads *N match(es).* or a message if none were found.

If the Title is empty, the status line reads **Enter a title to search for a movie.** The search uses only the Title text. It does not use the file name or the Release date.

### Searching for a TV Episode

Set **Video Kind** to **TV Show**. TagTiger then shows the TV fields and gives you four ways to search. All of them use the **Show** name, so fill that in first. If the file name is in the Plex style (`Show - S01E02 - Title.mp4`), TagTiger has already filled Show, Season, and Episode for you.

| Search button | Needs | Result |
|---------------|-------|--------|
| **Title** button (also Enter in Title, and **File > Search TMDB**) | Show, plus optional episode title in **Title** | Searches all shows that match the Show name, across all their seasons, for episodes whose name contains the Title text. The results appear as a **Show → Season → Episode** tree. If **Title** is empty, every episode of the matching shows is listed. The Season and Episode fields are ignored by this search. |
| **Show** button (also Enter in Show) | Show | Lists every show that matches the name as a tree. Expand a show to see its seasons, and a season to see its episodes. |
| **Season** button (also Enter in Season) | Show and Season number | Same tree, but each show is limited to that one season. |
| **Episode** button (also Enter in Episode) | Show, Season, and Episode numbers | Looks up that one episode and lists it in the flat Matches list. |

If the Show field is empty, the status line reads **Enter a show name in the Show field to search.** If Season or Episode is missing for those buttons, it tells you which number to enter.

![TV search results as a Show, Season, Episode tree](assets/tv_tree.png)

*Screenshot setup: open a file named like `Breaking Bad - S01E02 - Cat's in the Bag.mp4` (see [Sample Files for Screenshots](#sample-files-for-screenshots)), set Video Kind to TV Show, enter the episode name in Title and click its search button. Expand a show and a season in the Matches tree and select one episode.*

### Choosing a Match

Click a row in the **Matches** list (or an episode row in the tree). TagTiger fetches the full details from TMDB (the status line shows *Loading details…* or *Loading S01E02 details…*) and then fills in the fields. The status then reads **Details loaded. Edit fields and pick a poster.**

What a match changes:

- **Movie match:** Title, Video Kind, Release date, Rating (US MPAA certification), Summary (the movie's tagline, or its synopsis if there is no tagline), Long Description, Genres, Cast (up to the first 20 names), Directors, Producers, Screenwriters, Studio, and the list of Poster choices.
- **TV episode match:** the episode's own Title, air date, summary, and description, plus Show, Season, Episode, Episode ID, TV Network, the cast and crew, the US TV rating, and the choices for artwork (episode stills first, then the show's posters).
- **Locked fields are not changed** (see [Field Locks](#field-locks)).
- **Definition is never changed** by a match. It always comes from the actual video.
- **The current poster is not changed** by a match. Click a poster in **Poster choices (TMDB)** to apply one.

You can select a different match as often as you like. Nothing is written to the file until you choose **Write Tags**.

### Editing Fields

Every field is an ordinary text box or drop-down, so you can fix anything TMDB gets wrong or fill in a file that TMDB does not know (home videos, for example).

- **Lists** (Genres, Cast, Directors, Producers, Screenwriters) are comma-separated. Spaces around names are trimmed and empty entries are dropped.
- **Release date** must be in the form `YYYY-MM-DD`, for example `1999-03-31`. A value in any other form is not saved: the file ends up without a release date.
- **Summary** is limited to 255 characters when written. Use **Long Description** for longer text.
- **Studio** is written both as the studio tag and inside the cast-and-crew data.
- Changes are kept in memory. The file is unchanged until you choose **Write Tags**.

![Fields editor showing movie details, with Title, Release date, and Studio locked](assets/fields_editor.png)

*Screenshot setup: after choosing a movie match, scroll the editor so that Title through Long Description are visible, with a few Lock boxes ticked.*

### Field Locks

Each field (except Definition) has a **Lock** check box. A locked field is protected:

- It is **grayed out and cannot be typed in**.
- It is **left alone when you select a different match**, so you can try several matches without losing the value you typed or checked.

Typical uses: lock **Title** after you correct it so that a match does not replace it, lock **Rating** to keep a rating you chose, and lock **Poster** to keep a custom cover while you compare matches.

A locked **Poster** also prevents clicking a poster in the grid, pasting, cutting, and dropping an image onto the window. Untick Lock to change it again.

Locks are only for the current editing session. They are not saved in the file and reset when you open another file.

### Video Kind, Definition, and Rating

**Video Kind** sets the media kind that players use to sort the file:

| Choice | Meaning |
|--------|---------|
| (none) | No kind is written. |
| Movie | Shown under Movies. |
| TV Show | Shown under TV Shows. Reveals the TV fields. |
| Music Video | Shown under Music Videos. |
| Home Video | Shown under Home Videos. |
| Booklet | Marks the file as a booklet item (media kind 11). |

**Definition** records SD / HD / 4K for players. When you open a file, TagTiger measures the video track and picks the value:

| Choice | Chosen when the video is… |
|--------|---------------------------|
| SD | up to 576 lines tall and up to 1024 wide |
| HD 720p | taller than 576 lines (or wider than 1024) up to 720 lines (or 1280 wide) |
| HD 1080p | taller than 720 lines (or wider than 1280) up to 1080 lines (or 1920 wide) |
| 4K | taller than 1080 lines or wider than 1920 |

You can change it by hand (for example to (none)). The detected frame size (such as `1920x1080`) is shown beside the drop-down.

**Rating** offers these values. The choice is stored in the iTunes content-rating format, with the system that matches the kind of label:

| Group | Values |
|-------|--------|
| (none) | No rating is written. |
| US movie (MPAA) | G, PG, PG-13, R, NC-17, Not Rated |
| US TV | TV-Y, TV-Y7, TV-G, TV-PG, TV-14, TV-MA |

TMDB supplies the US certification when it has one. Files that were tagged by older software with the label "Unrated" appear as **Not Rated**.

### Posters

TagTiger can use cover art from TMDB or from any image you have.

**Using a TMDB poster:** click a thumbnail in **Poster choices (TMDB)**. TagTiger downloads the full-size image and makes it the current poster. Double-click a thumbnail to preview it larger first.

**Using your own image:**

- Copy an image (from a browser, an image editor, or a file manager) and choose **Edit > Paste** (Ctrl/Cmd+V) with the poster selected. The status line reads **Poster pasted.** If the clipboard has no image, it reads **No image on clipboard.**
- **macOS:** drag an image file (PNG or JPEG) from Finder onto the window. The poster is replaced: **Poster replaced from dropped image.**

**Removing, copying, and reusing posters:**

- Select the current poster and choose **Edit > Cut** to remove it (**Poster cut.**). Saving then writes the file without a cover.
- Select the current poster, or a poster in the TMDB grid, and choose **Edit > Copy** to put the image on the clipboard.

**Saved format:** posters are saved in the file as JPEG or PNG. The size appears below the current poster.

All poster changes can be undone. A locked poster cannot be changed (**Poster is locked.**).

![Poster choices grid with one thumbnail selected and the current poster above it](assets/poster_grid.png)

*Screenshot setup: after choosing a movie match, scroll down to the Poster choices grid, with one thumbnail selected and the current poster visible above it.*

![Enlarged poster view](assets/poster_lightbox.png)

*Screenshot setup: double-click a thumbnail in the Poster choices grid.*

### Undo and Redo

**Edit > Undo** (Ctrl/Cmd+Z) and **Edit > Redo** (Ctrl/Cmd+Shift+Z) step through your changes to the fields, the drop-downs, Fast-start, and the poster. A run of typing in one field counts as one step, so Undo takes you back to how the field looked before you started typing. Undo and Redo are available after you open a file, and the history is cleared when you open another file.

While you are typing in a text field, Ctrl/Cmd+Z may also be handled by the text field itself.

### Fast-start (Web-Optimized Layout)

An MP4 file stores an index (the `moov` box) either before the video data (**fast-start**) or after it. Fast-start files begin playing sooner when streamed over a network. The **Fast-start** check box, next to **Video Kind**, shows the layout the file has now. Tick or untick it to choose the layout you want on save.

- If you leave it as it was, TagTiger edits the tags in place and does not move the video data. This is quick, even for large files.
- If you change it, the whole file is rewritten into the new layout. This takes time on a large file, and the progress bar shows **Copying** and then **Optimizing layout**. The original file is replaced only when the new copy is complete, so an interruption does not corrupt it. Make sure the disk has room for a second copy of the file while it works.

The result dialog tells you which happened: **“name.mp4” was updated in place** or **“name.mp4” was rewritten (media shifted)**.

### Writing Tags

Choose **File > Write Tags** (Ctrl/Cmd+S) or click the disk button. TagTiger writes:

- All fields as they appear in the editor,
- The current poster (or no cover, if none),
- The layout chosen with Fast-start.

When it is done:

- The status line reads **Saved: name.mp4**.
- An **Update complete** dialog shows whether the file was updated in place or rewritten. It closes by itself after 3 seconds, or when you click **OK**.
- If you are not licensed, a donation splash appears after every 5th successful write (see [License Key](#license-key)).

While a save is running, Open, Write Tags, and the search buttons are disabled. If a save fails (for example the file is read-only or on a locked disk), the status line shows **Error:** followed by the reason, and the file is left as it was.

![Update complete dialog](assets/update_complete.png)

*Screenshot setup: write tags to a copy of the sample file and capture the dialog within its 3-second display.*

![Progress bar while rewriting a file for a Fast-start change](assets/saving_progress.png)

*Screenshot setup: tick Fast-start on a file that is not fast-start (or untick it on one that is) and write the tags. Use a larger sample file (several hundred MB) so that the progress bar stays visible long enough to capture.*

> **Tip:** Work on a copy of a file the first time you use TagTiger, to see exactly what it does.

### Settings

Open **Settings** from **TagTiger > Settings…** (macOS, Cmd+,) or **File > Settings…** (Windows, Linux).

| Setting | Choices | Notes |
|---------|---------|-------|
| **Theme** | Light, Dark | Applies immediately, so you can preview it. The default is Dark. |
| **Font Size** | System, Small, Medium, Large | Applies immediately. **System** uses your operating system's font size. Small is 12 px, Medium 15 px, Large 18 px. |
| **TMDB Bearer Token** | Your v4 read access token | The text is hidden as you type. A link below it opens the TMDB API page. |

Click **Save** to keep your changes (the status line reads **TMDB token saved.**). **Cancel** closes the dialog and puts the theme and font size back as they were. Pressing **Enter** in the token field also saves.

**Where the token comes from.** When TagTiger needs TMDB it uses, in this order:

1. The token saved in Settings.
2. The environment variable `TMDB_BEARER_TOKEN`.
3. The environment variable `TMDB_API_KEY` (an older "v3 API key").

If none is set, a **TMDB credential required** dialog appears when you search. It offers **OK** and **Open Settings…**.

![Settings dialog with an empty TMDB Bearer Token field](assets/settings_dialog.png)

*Screenshot setup: open Settings with the token field empty or showing a fake placeholder. Never capture a real token.*

![TMDB credential required dialog](assets/no_credential.png)

*Screenshot setup: with no token saved and no TMDB environment variables set, click a search button.*

### Filename Conventions

TagTiger understands Plex-style file names, which also work well with most media libraries.

| Kind | Example file name |
|------|-------------------|
| Movie | `The Matrix (1999).mp4` |
| Movie (dots) | `The.Matrix.1999.1080p.mp4` |
| TV episode | `Breaking Bad - S01E02 - Cat's in the Bag.m4v` |
| TV episode (compact) | `The.Office.S03E10.720p.mp4` |
| TV episode in folders | `Show Name/Season 01/S01E02.mp4` (the show name is taken from the parent folder when the file name has none) |

Rules:

- **TV episodes** are recognized by an `S` + season number + `E` + episode number (case-insensitive, such as `s01e02`), with a season of 1–2 digits and an episode of 1–3 digits. Dots and underscores in the name become spaces.
- **Movies** are everything else. A year such as `1999` or `(1999)` ends the title.
- In the GUI, the file name is used to prefill **Show**, **Season**, and **Episode** when the file's tags do not have them. Movie titles are not taken from the name: type or check the Title yourself.
- In the command-line tool, `search` parses the file name as a movie or episode and `tag --tv` uses its season and episode numbers (see [The Command-Line Tool](#the-command-line-tool)).

### Metadata Written to the File

TagTiger writes standard iTunes-style MP4 tags, so players that read iTunes metadata can use them.

| Field in TagTiger | Stored as |
|-------------------|-----------|
| Title | `©nam` |
| Release date | `©day` |
| Summary and Long Description | `desc` (short) and `ldes` (long) |
| Genres | `©gen` |
| Rating | `iTunEXTC` (for example `mpaa|PG-13|300|`) |
| Video Kind | `stik` (Movie 9, TV Show 10, Music Video 6, Home Video 0, Booklet 11) |
| Definition | `hdvd` (SD 0, 720p 1, 1080p 2, 4K 3) |
| Studio | `©pub` and the studio entry of `iTunMOVI` |
| Cast, Directors, Producers, Screenwriters | `iTunMOVI` property list, in the `com.apple.iTunes` free-form atom |
| Poster | `covr` (JPEG or PNG) |
| Show, Network, Season, Episode, Episode ID | `tvsh`, `tvnn`, `tvsn`, `tves`, `tven` |

TagTiger does not change the video or audio streams.

### Keyboard Shortcuts

| Action | Windows / Linux | macOS |
|--------|-----------------|-------|
| Open a file | Ctrl+O | Cmd+O |
| Write Tags | Ctrl+S | Cmd+S |
| Search TMDB | Ctrl+F | Cmd+F |
| Undo | Ctrl+Z | Cmd+Z |
| Redo | Ctrl+Shift+Z | Cmd+Shift+Z |
| Cut / Copy / Paste poster | Ctrl+X / C / V | Cmd+X / C / V |
| Settings | (File menu) | Cmd+, |
| Quit | Ctrl+Q | Cmd+Q |
| Search from a field | Enter in Title, Show, Season, or Episode | same |

### The Command-Line Tool

TagTiger includes a command-line program, `tagtiger`, for scripting and batch work. It uses the same tagging code as the app.

**Installing it**

- **macOS:** choose **Help > Install Command-Line Tool…**. This links `/usr/local/bin/tagtiger` to the program inside the app. If `/usr/local/bin` needs administrator rights, macOS asks for your password. The status line then reads **Installed CLI: run `tagtiger --help`.** If you cancel, it reads **CLI install cancelled.** The tool is inside the app, so keep the app in place (usually Applications).
- **Windows:** choose the command-line component in the installer, and tick **Add the command-line tool to your PATH**.
- **Linux:** the package installs `tagtiger` on your PATH.

**Credentials.** The command-line tool reads the token from the environment only. It does **not** use the token saved in the app's Settings:

```sh
export TMDB_BEARER_TOKEN=your_v4_read_access_token
```

(The older `TMDB_API_KEY` v3 key also works if the bearer token is not set.)

**Commands**

| Command | What it does |
|---------|--------------|
| `tagtiger search "The Matrix (1999).mp4"` | Parses the file name and lists matching titles with their TMDB ids. |
| `tagtiger search "Breaking Bad" "Pilot"` | Lists episodes of matching shows whose title contains "Pilot", as Show > Season > Episode. |
| `tagtiger inspect movie.m4v` | Prints the tags already in the file: title, release date, media kind, definition, rating, genres, studio, directors, cast, producers, screenwriters, summary, long description, whether cover art is present, and for episodes the show, episode ID, season, episode, and network. |
| `tagtiger tag movie.mp4 --id 603` | Fetches movie id 603 from TMDB and writes its tags and its first poster. |
| `tagtiger tag movie.mp4 --id 603 --no-artwork` | Writes the metadata but no poster. |
| `tagtiger tag "Show - S01E02.mp4" --id 1396 --tv` | Writes TV episode tags for show id 1396. The season and episode numbers come from the file name. |
| `tagtiger tag movie.mp4 --rating PG-13` | Changes only the rating, leaving every other tag and the cover as they are. No TMDB access is needed. |
| `tagtiger tag movie.mp4 --id 603 --rating R` | Fetches the tags, then uses the rating you gave instead of TMDB's. |

Notes:

- `--rating` accepts the same values as the Rating drop-down: G, PG, PG-13, R, NC-17, Not Rated, TV-Y, TV-Y7, TV-G, TV-PG, TV-14, TV-MA. Anything else is rejected, and the valid values are listed.
- `tag` without `--id` requires `--rating`.
- `tag` keeps the file's existing fast-start layout and, if TMDB gave no definition, sets it from the video size.
- `tagtiger --help` and `tagtiger <command> --help` show usage. `tagtiger --version` shows the version.
- The TMDB id is the number in `themoviedb.org/movie/603` or `themoviedb.org/tv/1396` (or the number in brackets in `search` results).

### Sample Files for Screenshots

This section is for the person preparing this guide's screenshots and can be removed once they are in place. TagTiger has no built-in demo data.

- A **movie**: a short public-domain film, or any small test clip, saved as `Night of the Living Dead (1968).mp4`. Never use a personal video.
- A **TV episode**: any small clip named like `Breaking Bad - S01E02 - Cat's in the Bag.mp4` (only the name matters for the search).
- A **large file** for the progress bar: a clip of several hundred MB that is not fast-start.
- Make copies of the clips first so the originals are not altered.

---

## AI Assistant

TagTiger does not include an AI assistant. All of the information it fills in comes from TMDB.

---

## File Locations

| File | Location | Purpose |
|------|----------|---------|
| Settings file | macOS and Linux: `~/.config/glowingcat/tagtiger-settings.json`. Windows: `.config\glowingcat\tagtiger-settings.json` in your user folder. | Stores your license email and key, the TMDB token, the Theme and Font Size, and the count of tag writes. The folder is private to your account. A settings file from older versions (`~/.tagtiger-settings.json`) is moved here automatically the first time TagTiger runs. |
| Your video files | Wherever you keep them | Tags are written into the file itself. No sidecar files are created. |
| Temporary files | Next to the video being saved | Named `.<name>.tagtiger.tmp`. They exist only while the file is being rewritten for a Fast-start change, and are removed when the save finishes or fails. |
| Application (macOS) | `/Applications/TagTiger.app` | The command-line program is at `Contents/MacOS/tagtiger-cli` inside it. |
| Command-line link (macOS) | `/usr/local/bin/tagtiger` | Created by **Help > Install Command-Line Tool…**. |

---

## Platform Support

| Platform | Status |
|----------|--------|
| macOS (Apple Silicon ARM64) | Full support. Intel Macs are not supported. |
| Windows (x64 and ARM64) | Full support, except dropping files from Explorer onto the window. |
| Linux (x64 and ARM64) | Full support, except dropping files from the file manager onto the window. |

TagTiger is written in Rust. Its window is built with the Slint toolkit, and the MP4 tags are written by TagTiger itself. No other tools such as ffmpeg or AtomicParsley need to be installed.

### Platform-Specific Notes

**macOS:**
- About and Settings are in the **TagTiger** menu, with the standard Quit.
- You can drag movie files and poster images onto the window or the Dock icon.
- **Help > Install Command-Line Tool…** is available only on macOS.
- Only Apple Silicon Macs are supported.

**Windows:**
- Settings and Quit are in the **File** menu, and About is in the **Help** menu.
- The installer can register TagTiger under **Open with** for `.mp4` and `.m4v` files, and add the command-line tool to your PATH.
- Dropping files from Explorer onto the window is not available. Use **File > Open…** or **Open with**.

**Linux:**
- Settings and Quit are in the **File** menu, and About is in the **Help** menu.
- TagTiger draws its window with OpenGL, so a working graphics driver is needed.
- Dropping files from the file manager onto the window is not available. Use **File > Open…** or **Open With**.

---

## Troubleshooting

| Problem | What to do |
|---------|-----------|
| **TMDB credential required** appears when I search | No token is saved. Open **Settings…**, paste your TMDB v4 **API Read Access Token** (not the short API Key), and click **Save**. |
| **Error:** with HTTP 401 or "Unauthorized" | The token is wrong or has been revoked. Copy the **API Read Access Token** from <https://www.themoviedb.org/settings/api> again. |
| Search returns **No matches** | Check the spelling of the Title and try fewer words. For TV, check the Show name. Titles are matched by TMDB, so the exact release title in your file name does not matter. |
| The TV search lists nothing for an episode title | The Title text must appear in the episode's TMDB name. Try a shorter piece of the title, or clear Title to list every episode of the show. |
| The Search button does nothing for a TV Show | Fill in the **Show** field. Season and Episode searches also need their numbers. The status line says what is missing. |
| A field changes back when I select another match | Tick that field's **Lock** box before choosing the match. |
| I cannot type in a field | The field is locked. Untick its **Lock** box. |
| My release date disappeared | The Release date must be `YYYY-MM-DD`. Other forms are not stored. |
| The Summary is shorter than I typed | The Summary is limited to 255 characters. Put the rest in **Long Description**. |
| The file will not open | Only `.mp4` and `.m4v` files can be opened. Convert other formats first. A damaged file may open with empty fields and then fail on save. |
| **Error:** when writing tags | Check that the file is not read-only or open in another program, that you can write to its folder, and that the disk is not full. Rewriting for a Fast-start change needs free space equal to the size of the file. |
| Saving takes a long time | You changed **Fast-start**, so the whole file is rewritten. Leave it unchanged to edit in place instantly. |
| The player does not show my poster or tags | Some players cache information. Re-scan the library, or re-add the file. Check with `tagtiger inspect file.mp4`, which prints what is actually in the file. |
| I cannot drag a file onto the window (Windows, Linux) | Dropping files from the operating system is available on macOS only. Use **File > Open…** or **Open With**. |
| **Help > Install Command-Line Tool…** is grayed out | It is available on macOS only. On Windows, use the installer's command-line option. On Linux, the package installs it. |
| `tagtiger` says to set `TMDB_BEARER_TOKEN` | The command-line tool does not read the token saved in the app. Set the environment variable (see [The Command-Line Tool](#the-command-line-tool)). |
| `tagtiger: command not found` after installing | On macOS, run **Help > Install Command-Line Tool…** again and open a new Terminal window. On Windows, sign out and in again so the PATH change takes effect. |
| I want to remove a saved token or license | Quit TagTiger, then delete the entries from `tagtiger-settings.json`, or delete the file (this also resets Theme and Font Size). |

---

### Feature Requests and Bug Reporting

You may report issues and request new features using our [GitHub issue tracker](https://github.com/richlesh/TagTiger/issues). You can also reach it from **About TagTiger > Report issues on GitHub**.

---

## License Key

TagTiger is free and open source software, but a license key helps support its continued development. Entering a key removes the registration reminders: the splash screen shown when the app starts, and the donation splash that appears after every 5th successful **Write Tags** while the app is unlicensed. Once licensed, **About TagTiger** shows a thank-you.

### How to Obtain a License Key

1. Open the purchase page in your web browser. You can reach it from the **License Key** dialog (click the link **Donate at Glowing Cat Software to get a license key.**) or from the link **Donate at Glowing Cat Software** on the startup splash.
2. Complete the purchase using **the email address you want the key tied to**. The key is generated from that address, so use one you can still find later.
3. Keep the license key you receive and the email address you used. Together they are your license.

The key is **16 characters** (letters and digits), usually written in four groups of four: `XXXX-XXXX-XXXX-XXXX`.

### Entering Your License Key

1. Open the **License Key** dialog: choose **Help > License Key…** (macOS, Windows, and Linux).
2. Type or paste the **email address** you used for the purchase into the first field (**Your email address**).
3. Type or paste the **16-character license key** into the second field. You can paste it with or without dashes, in upper or lower case. The dialog adds the dashes and capital letters for you.
4. When the email and key match, the **Save** button becomes active. Click **Save**.
5. A confirmation appears in the status line ("License saved. Thank you!") and the dialog closes. The registration reminders are gone from now on, and **About** shows that the app is licensed.

<div style="text-align: center;">

![License Key dialog](assets/LicenseKeyDialog.png){width=50%}

</div>

Use **Cancel** to close the dialog without saving. The email address is not case-sensitive and extra spaces before or after it are ignored. Your license key is checked on your own computer, so no internet connection is needed to enter it.

*Screenshot setup: open Help > License Key… with the fields empty, or with a clearly fake email such as `name@example.com` and a made-up key. Never show a real key.*

### Where Your License Is Stored

Your email address and license key are saved in the app's settings file, in a folder named `glowingcat` inside the `.config` folder of your home folder:

| System | Location |
|--------|----------|
| macOS and Linux | `~/.config/glowingcat/tagtiger-settings.json` |
| Windows | `.config\glowingcat\tagtiger-settings.json` in your user folder (`C:\Users\<you>`) |

The key is remembered between sessions. To move a license to another computer, enter the same email and key there. To remove a license from this computer, delete the license entries from the settings file while the app is closed (or delete the settings file, which also resets your other settings).

### License Key Troubleshooting

| Problem | What to do |
|---------|-----------|
| **Save** stays gray | The email and key do not match. Check that the email is exactly the address used for the purchase (watch for typos and for a different address than the one you expected), and that the key has 16 characters. |
| Pasted key looks different | That is normal: the dialog removes characters that are not letters or digits, makes letters uppercase, and adds a dash after every fourth character. |
| The reminder still appears after saving | Close and reopen the app, then open **About TagTiger** to confirm it says the app is licensed. Re-enter the email and key if it does not. |
| The license is gone after reinstalling or on a new computer | Settings live in your home folder, not in the app. Enter the same email and key again. |
| You cannot find your key | Search your mailbox for the purchase receipt. If it is not there, contact Glowing Cat Software at [glowingcatsoftware.com](https://glowingcatsoftware.com) or through the app's GitHub issue tracker. |

### Why Support Open Source?

TagTiger is released under the GNU General Public License v3.0, which means it is free to use, study, modify, and share. Open source software like this is often maintained by small teams or individuals who rely on community support to keep improving it.

Purchasing a license key, even though the software is free, directly funds:

- **Ongoing development**: new features, platform support, and other enhancements
- **Bug fixes and maintenance**: keeping the app stable across macOS, Windows, and Linux
- **Long-term sustainability**: ensuring the project remains actively maintained

If TagTiger is useful to you, considering a license purchase is a meaningful way to help sustain the open source ecosystem.

---

## License

TagTiger is © 2026 Glowing Cat Software, released under the GNU General Public License v3.0 or later (GPL-3.0-or-later).

This product uses the TMDB API but is not endorsed or certified by TMDB. Movie, TV, and poster data come from [The Movie Database](https://www.themoviedb.org).
