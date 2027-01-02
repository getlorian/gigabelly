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

Change the `BRAND` line in `ui/src/brand.ts`. Buttons, links and all shades of Belly derive from it. Run `npm run icon` afterwards to update the app icon, the widget pictures and the HTML report. The bar of the macOS widget has its own copy of the color in `src-tauri/widget/DiskView.swift`.

Colors with a meaning are in `ui/src/app.css` and do not depend on the brand color: permanent deletion (`--danger`), cleanable (`--pickle`), folders and file types. The name is written `GigaBelly` in text and `gigabelly` in the logo.

### Fonts

There are three, all defined at the top of `ui/src/app.css`:

- `--logo` (DynaPuff): the logo only
- `--display` (Nunito): titles, large numbers (`.figure`) and Belly's lines (`.voice`)
- `--ui` (system font on macOS, Geist on Windows): lists, menus, buttons, file names and paths

Font sizes come from the nine-step scale in the same place.

### Replacing the mascot

Write a component in `ui/src/mascot/` that takes `MascotProps` and add a line to `MASCOTS` in `index.ts`. With more than one mascot, a choice appears in the settings.

Belly's behavior is in the lists of `ui/src/mascot/moves.ts`. A new reaction or scene is a new entry in a list. The physics of the hat are in `hat.ts`, picking up and throwing in `ui/src/lib/fling.ts`, and reactions to delete buttons and to your absence in `ui/src/lib/whims.svelte.ts`. The dates of the winter snow are `FROM` and `TO` in `ui/src/lib/season.svelte.ts`, its behavior is in `snow.ts`. The timing of the New Year show is `SHOW` in `moves.ts`. It plays every year: at midnight, or on the first visit from January 1 to 7 once there is a scan. The fireworks spell the current year. To see it, add `#scan&now=2030-01-01T10:00:00` to the address of `npm run ui`. Any year works.

### README images

The pictures in `docs/` are made from the Belly in the app (`ui/src/art/Art.svelte`). To renew them, run `tools/record-art.sh` while `npm run ui` is open. macOS only.

The screenshots (`map`, `diet`, `confirm`, `check`) show the made-up data of the preview, in a window of 1180 by 780 points. Each exists in both themes, the dark one with `-dark` in its name. Open for example `#scan&view=map&lang=en&theme=dark`, with the snow turned off or a date outside the winter, such as `&now=2026-10-15T10:00:00`.

### Third-party licenses

After changing a dependency, run `npm run licenses`. It rewrites `THIRD_PARTY_LICENSES.txt`, which is included in the packages.

### Menu bar window and notifications

The window at the menu bar or tray icon is a page of its own (`ui/glance.html`, `src-tauri/src/glance.rs`). It shows numbers and can repeat the last scan. The system draws the glass behind it, which needs `macOSPrivateApi` for a transparent page. Other buttons in it and clicks on notifications (`notices.rs`) ask the main window to open a page, listed in `Visit` in `watch.rs`. To see it in a browser, open `/glance.html#scan` while `npm run ui` is running. Notifications do not appear in `npm run dev` on a Mac, because the system requires an app bundle.

### Widget

The macOS widget is a small Swift program in `src-tauri/widget`. `npm run build` compiles it with `tools/widget.sh` and puts it into the app, which needs the Xcode command line tools. It runs in a sandbox, reads only the free space of the system disk and gets nothing from the app. Its pictures of Belly are made by `npm run icon`. `npm run dev` does not include it.

### Signing the Mac package

`npm run build` signs ad hoc, which is enough for your own computer. For a release, set `APPLE_SIGNING_IDENTITY` to a Developer ID Application certificate in your keychain. The app runs with the hardened runtime; its only exception, in `src-tauri/entitlements.plist`, lets it ask Finder to empty the Trash.

`tools/release-mac.sh` does all of it: it builds the app and the `belly` command for both processors, signs them and has them notarized. It needs a login saved once with `xcrun notarytool store-credentials gigabelly`. The files end up in `target/release-mac`.

### Updates

The app installs a new version by itself when the user clicks Update. For that it reads `latest.json` from the latest GitHub release and checks the signature of the package. This signature is separate from the ones of Apple and Microsoft.

Once: `npx tauri signer generate -w ~/.tauri/gigabelly.key`, then put the public key into `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`. Keep the private key and its password out of the repository and back them up. Without them, existing copies of the app can never be updated again.

For each release:

1. Run `tools/release-mac.sh`.
2. Copy the packages of the same version built by the GitHub workflow (the Windows installer and the `belly` command for Windows and Linux) into `target/release-mac/<version>`.
3. Set `TAURI_SIGNING_PRIVATE_KEY_PATH` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, then run `node tools/release-update.mjs`.
4. Create the release as a draft with the tag `v<version>`, upload all files of the folder except `.sig`, and only then publish it. The app sees a release as soon as it is public.
5. In [homebrew-tap](https://github.com/getlorian/homebrew-tap), set `version` and `sha256` in `Casks/gigabelly.rb` to those of the new `.dmg`. The checksum is in `SHA256SUMS`.
6. For winget, send a pull request to [winget-pkgs](https://github.com/microsoft/winget-pkgs) that adds the new version under `manifests/l/Lorian/GigaBelly`, with the address and checksum of the Windows installer.

### Adding texts and rules

- Texts and Belly's denials: `ui/src/lib/i18n.ts`
- Achievements: `ui/src/lib/achievements.ts`
- Cleanup rules: `crates/core/src/rules.rs`

## Safety rules

1. The interface cannot send a path to be removed. It sends item numbers, the scan they belong to and the one-time token of a confirmed plan. Numbers from an older scan are rejected.
2. Nothing is deleted permanently. Everything goes to the system trash. There are two exceptions, and both ask separately: "Empty trash" empties the whole trash, and its choice "Only what I removed here" erases items from the undo list after checking that each is still the same file in a trash folder (`erase.rs`).
3. System folders, keys (such as `.ssh`), home folders and the inside of app packages, virtual machines and iPhone backups are off limits (`guard.rs`).
4. Every item is checked again right before it is moved. A file that changed since the scan is not touched. If the scan is older than 10 minutes, folders are measured again and changes are shown in the confirmation.
5. At least one copy always remains when duplicates or similar photos are removed. This also holds if they were selected there and removed from another page, and if the other copy is in a selected folder. Only selecting the folders around all copies removes them all. App data, software projects and hidden folders are not searched for duplicates, because the copies there are needed.
6. There is no telemetry. The only network access is the update check: at most once a day the app asks the GitHub release page for the latest version number. It can be turned off. The new version is downloaded only when the user clicks Update, and installed only if its signature matches the public key in `tauri.conf.json` (`update.rs`).
7. A place on the "Hands off" list, its contents and the folders around it cannot be removed.
8. A folder with a running program inside is not moved (macOS).
9. The last fifty cleanups can be undone. Undo verifies that the file in the trash is the same one and never overwrites anything. Each moved item is noted at once (`undo.part`), so a cleanup that was cut off can be undone too. If the app is closed during a cleanup or a move, it asks first and then stops after the current item (`leave.rs`).
10. If an app cannot be removed, its data is not touched either. On Windows only the program's own registered uninstaller removes it. Its folder never goes to the trash, and what it left in `AppData` is offered only after its registry entry is gone, never preselected (`programs.rs`). Games managed by a store are removed only by that store (`stores.rs`).
11. Items in iCloud, Dropbox, OneDrive and Google Drive are pointed out in the confirmation, because they disappear from other devices too.
12. If the "Hands off" list cannot be read, it is restored from its backup. If that fails too, nothing is removed until the user has reviewed the list.
13. The cache of a running program is not removed. Build files of a project changed in the last two weeks are never offered as safe. Caches that also hold something that does not come back, such as the local history of JetBrains IDEs, are never offered as safe either.
14. Moving to another disk copies first, reads the copy back from that disk and compares it. Only then does the original go to the trash. Nothing on the other disk is overwritten, and an interrupted copy leaves the original in place (`relocate.rs`). App data, hidden folders, network drives and files that are only in the cloud are left out.
15. While the copy on the other disk cannot be checked, the original is not erased by "Only what I removed here".
16. Browser profiles, password vaults, crypto wallets, photo libraries, messages, mail and notes in the places listed in `sensitive.rs` can be removed, but the confirmation points them out. Password vaults such as `.kdbx` and `wallet.dat` files are also found inside a selected folder. Caches inside a profile are not reported.
17. The confirmation points out git projects with changes or commits that were not sent to a server (`unsent.rs`). It asks the installed git, which must not run commands from the settings of the project or use the network. A project that cannot be checked is pointed out too.

## Data stored on this computer

On macOS in `~/Library/Application Support/app.gigabelly.desktop`, on Windows in `%APPDATA%\app.gigabelly.desktop`: `state.json` (settings) and its backup `state.backup.json`, `history.json` (weight history), `scans/` (last scan of up to five places, including file names) with its list `scans.json`, `undo.json` (last fifty cleanups), `log.txt` (starts, error codes and crashes, without file names), `moves.json` (what was moved to other disks) and `cleaned.json` (folders that were cleaned, to tell which fill up again). A damaged settings file is set aside as `state.damaged.json`. Without this folder the app starts from scratch.

## For IT

The `belly` command runs on macOS, Windows and Linux and only reads. The app itself does not exist for Linux.

```sh
belly scan /srv --format json --private   # also table, csv, html
belly scan D:\ --gentle                   # with two threads
belly scan /srv --skip /srv/backup        # leave out this folder
belly disks --fail-above 90               # exit code 2 if any disk is more than 90% full
```

## Known limits

- The Windows package is not signed. That needs a Windows code signing certificate.
- A complete result on macOS needs Full Disk Access. The app shows how many folders it could not read. Users who don't want to grant it can choose single folders; the others are then left out of the scan.
- Preview exists only on macOS.
- Of the stores that manage games themselves, Steam and Epic Games are known on macOS. On Windows, games of other stores are listed if the store registers them with the system. Epic Games can only be opened, not asked to remove a certain game.
- On Windows, HEIC photos cannot be opened, so they are missing from the search for look-alikes. The page shows how many.
- On Windows, items that did not go through a Recycle Bin (bin switched off, item too large) cannot be undone. Microsoft Store apps are not listed, and leftovers are found only for programs removed while GigaBelly is open.
- Apps from the App Store need administrator rights and have to be removed in Finder. Small settings files of apps in `Library/Preferences` stay.
- Hard links on Windows (mostly in `C:\Windows\WinSxS`) are counted more than once, so the total can look larger than it is.
- APFS clones are counted separately in a scan, but not as waste in the duplicate search.
