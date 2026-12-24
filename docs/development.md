# Developer notes

[Türkçe](development.tr.md) · [README](../README.md)

The engine is written in Rust, the window uses Tauri 2 and the interface Svelte 5.

## Running it

You need Node 20+ and [Rust](https://rustup.rs). On Windows also the Visual Studio C++ Build Tools.

```sh
npm run setup     # once
npm run dev       # run the app in development mode
npm run build     # make a package, in target/release/bundle
npm test          # all tests
npm run ui        # only the interface, in a browser, with made-up data
```

If `npm run build` asks for permission to control Finder on a Mac, use `CI=true npm run build`.

## Structure

| Folder | Contents |
|---|---|
| `crates/core` | Engine: scan, search, duplicates, cleanup rules, safety |
| `crates/cli` | The `belly` command for servers and scripts, read-only |
| `src-tauri` | Desktop shell and the commands the interface can call |
| `ui` | Interface |

### Brand color

Change the `BRAND` line in `ui/src/brand.ts`. Buttons, links and all shades of Belly derive from it. Run `npm run icon` afterwards to update the app icon and the HTML report.

Colors with a meaning are in `ui/src/app.css` and do not depend on the brand color: permanent deletion (`--danger`), cleanable (`--pickle`), folders and file types. The name is written `GigaBelly` in text and `gigabelly` in the logo.

### Fonts

There are three, all defined at the top of `ui/src/app.css`:

- `--logo` (DynaPuff): the logo only
- `--display` (Nunito): titles, large numbers (`.figure`) and Belly's lines (`.voice`)
- `--ui` (system font on macOS, Geist on Windows): lists, menus, buttons, file names and paths

Font sizes come from the nine-step scale in the same place.

### Replacing the mascot

Write a component in `ui/src/mascot/` that takes `MascotProps` and add a line to `MASCOTS` in `index.ts`. With more than one mascot, a choice appears in the settings.

Belly's behavior is in the lists of `ui/src/mascot/moves.ts`. A new reaction or scene is a new entry in a list. The physics of the hat are in `hat.ts`, picking up and throwing in `ui/src/lib/fling.ts`, and reactions to delete buttons and to your absence in `ui/src/lib/whims.svelte.ts`. The dates of the winter snow are `FROM` and `TO` in `ui/src/lib/season.svelte.ts`, its behavior is in `snow.ts`. The timing of the New Year show is `SHOW` in `moves.ts`. To see it, add `#now=2027-01-01T10:00:00` to the address of `npm run ui`.

### README images

The pictures in `docs/` are made from the Belly in the app (`ui/src/art/Art.svelte`). To renew them, run `tools/record-art.sh` while `npm run ui` is open. macOS only.

### Adding texts and rules

- Texts and Belly's denials: `ui/src/lib/i18n.ts`
- Achievements: `ui/src/lib/achievements.ts`
- Cleanup rules: `crates/core/src/rules.rs`

## Safety rules

1. The interface cannot send a path to be removed. It sends item numbers, the scan they belong to and the one-time token of a confirmed plan. Numbers from an older scan are rejected.
2. Nothing is deleted permanently. Everything goes to the system trash. There are two exceptions, and both ask separately: "Flush" empties the whole trash, and its choice "Only what I removed here" erases items from the undo list after checking that each is still the same file in a trash folder (`erase.rs`).
3. System folders, keys (such as `.ssh`), home folders and the inside of app packages are off limits (`guard.rs`).
4. Every item is checked again right before it is moved. A file that changed since the scan is not touched. If the scan is older than 10 minutes, folders are measured again and changes are shown in the confirmation.
5. At least one copy always remains when duplicates or similar photos are removed.
6. There is no telemetry. The only network access is the update check: at most once a day the app asks the GitHub release page for the latest version number. It downloads and installs nothing, and it can be turned off.
7. A place on the "Hands off" list, its contents and the folders around it cannot be removed.
8. A folder with a running program inside is not moved (macOS).
9. The last fifty cleanups can be undone. Undo verifies that the file in the trash is the same one and never overwrites anything.
10. If an app cannot be removed, its data is not touched either. On Windows only the program's own registered uninstaller removes it. Its folder never goes to the trash, and what it left in `AppData` is offered only after its registry entry is gone, never preselected (`programs.rs`).
11. Items in iCloud, Dropbox, OneDrive and Google Drive are pointed out in the confirmation, because they disappear from other devices too.
12. If the "Hands off" list cannot be read, it is restored from its backup. If that fails too, nothing is removed until the user has reviewed the list.
13. The cache of a running program is not removed. Build files of a project changed in the last two weeks are never offered as safe.
14. Moving to another disk copies first, reads the copy back from that disk and compares it. Only then does the original go to the trash. Nothing on the other disk is overwritten, and an interrupted copy leaves the original in place (`relocate.rs`). App data, hidden folders, network drives and files that are only in the cloud are left out.
15. While the copy on the other disk cannot be checked, the original is not erased by "Only what I removed here".

## Data stored on this computer

On macOS in `~/Library/Application Support/app.gigabelly.desktop`, on Windows in `%APPDATA%\app.gigabelly.desktop`: `state.json` (settings) and its backup `state.backup.json`, `history.json` (weight history), `scans/` (last scan of up to five places, including file names) with its list `scans.json` and `undo.json` (last fifty cleanups) and `moves.json` (what was moved to other disks). A damaged settings file is set aside as `state.damaged.json`. Without this folder the app starts from scratch.

## For IT

```sh
belly scan /srv --format json --private   # also table, csv, html
belly scan D:\ --gentle                   # with two threads
belly scan /srv --skip /srv/backup        # leave out this folder
belly disks --fail-above 90               # exit code 2 if any disk is more than 90% full
```

## Known limits

- Packages are not signed. Distribution needs an Apple Developer and a Windows code signing certificate.
- A complete result on macOS needs Full Disk Access. The app shows how many folders it could not read. Users who don't want to grant it can choose single folders; the others are then left out of the scan.
- Preview exists only on macOS.
- On Windows, HEIC photos cannot be opened, so they are missing from the search for look-alikes. The page shows how many.
- On Windows, items that did not go through a Recycle Bin (bin switched off, item too large) cannot be undone. Microsoft Store apps are not listed, and leftovers are found only for programs removed while GigaBelly is open.
- Apps from the App Store need administrator rights and have to be removed in Finder. Small settings files of apps in `Library/Preferences` stay.
- Hard links on Windows (mostly in `C:\Windows\WinSxS`) are counted more than once, so the total can look larger than it is.
- APFS clones are counted separately in a scan, but not as waste in the duplicate search.
