<div align="center">

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/hero-still.webp">
  <img src="docs/hero.webp" width="880" alt="Belly, an orange clay creature in a black beanie, stands next to a storage bar with a bite taken out of it and looks away.">
</picture>

<h3>Your storage. His lunch.</h3>

Your disk is full and nobody knows why. Belly does. He just won't admit it.<br>GigaBelly shows you what takes up the space on your Mac or PC and helps you get it back.

**Free** · **No account** · **No tracking** · **English and Turkish**

[Türkçe](README.tr.md)

</div>

<br>

## Three steps

<table>
  <tr>
    <td width="33%"><img src="docs/find.webp" alt="Belly swallows a small block"></td>
    <td width="33%"><img src="docs/choose.webp" alt="Belly is squashed under a heavy block on his head"></td>
    <td width="33%"><img src="docs/undo.webp" alt="Blocks fly back to Belly"></td>
  </tr>
  <tr>
    <td valign="top"><b>1. Find it</b><br>Scan your disk and see what is big, old, or there twice.</td>
    <td valign="top"><b>2. You choose</b><br>Pick what goes. Nothing moves until you confirm.</td>
    <td valign="top"><b>3. Changed your mind?</b><br>Everything waits in the trash. GigaBelly can put it back.</td>
  </tr>
</table>

## A look inside

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/map-dark-en.webp"><img src="docs/map-en.webp" alt="The map: folders as circles, the largest one in orange, with a list of sizes next to it"></picture>

<table>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/diet-dark-en.webp"><img src="docs/diet-en.webp" alt="Junk files: caches and logs that rebuild themselves, and old installers and iPhone backups to check first"></picture></td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/confirm-dark-en.webp"><img src="docs/confirm-en.webp" alt="The confirmation lists three files, 130 GB in total, and asks whether to move them to the trash"></picture></td>
  </tr>
  <tr>
    <td valign="top">What is safe to remove is kept apart from what only you can judge.</td>
    <td valign="top">You see every file before it goes.</td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%"><img src="docs/check-en.webp" alt="The overview in the light theme says there is enough space, offers to free up 120 GB in a green box and shows 18.4 GB waiting in the trash"></td>
    <td width="50%"><img src="docs/check-dark-en.webp" alt="The same overview in the dark theme"></td>
  </tr>
  <tr>
    <td valign="top"><b>Light</b></td>
    <td valign="top"><b>Dark</b></td>
  </tr>
</table>

It follows your system. You can also pick one in the settings.

## What's on the menu

| Section | What you get |
|---|---|
| **Clean up** | What can go right now: caches, logs and old installers. If you write code, also `node_modules`, build output and package caches. The Forgotten tab lists downloads and screenshots that have been lying around for months. A health check tells how your disk and battery are doing and whether you have a backup |
| **Files** | A map of where your space went, your largest files, big files you haven't changed in years, and duplicates, including photos that look alike |
| **Apps** | Removes an app together with what it left behind, and shows what starts on its own with the computer |
| **Trash** | Put things back, or empty it and get the space |
| **Settings** | Also shows what grew since last time, saves a report and keeps your achievements |

Need 20 GB right now? Say so, and Belly makes a list. Want to keep it, just not here? Belly moves it to another disk.

Rather have no jokes? Turn off Belly's comments in the settings. He will try to understand.

## Your files are safe with him

He eats everything, but he has manners.

- Files go to the trash. They are only deleted for good when you empty the trash and confirm.
- System files and your keys are off limits. So is anything you put on the "Hands off" list.
- When you clean up duplicates, one copy always stays.
- If a folder holds a browser profile, a password manager, a crypto wallet or a git project you haven't pushed, he says so before you confirm.
- Deleting something from iCloud, Dropbox, OneDrive or Google Drive also deletes it from your other devices. He reminds you of that too.
- Nothing about your files leaves the computer. The app only goes online for its own updates: it asks GitHub once a day for the latest version (you can turn that off) and downloads it when you click Update.

## Get GigaBelly

Download it from [Releases](https://github.com/getlorian/gigabelly/releases/latest):

- **Mac** (macOS 12 or later, Apple silicon and Intel): the `.dmg` file. Drag GigaBelly to Applications. Or with [Homebrew](https://brew.sh): `brew install --cask getlorian/tap/gigabelly`
- **Windows** (beta): the `.exe` file. Run it to install. Or with winget: `winget install Lorian.GigaBelly`

The Mac app is signed and checked by Apple. The Windows package is not signed yet, so Windows warns you the first time: choose **More info > Run anyway**.

GigaBelly is young. It is developed on Macs with Apple silicon and has been tested on a Windows PC.

### For the terminal

`belly` is the same scan as a command, for scripts and servers. It only looks and cannot remove anything. The `belly_…` files on the [Releases](https://github.com/getlorian/gigabelly/releases/latest) page are for macOS, Windows and Linux.

```sh
belly scan ~/Downloads        # what is large in there
belly disks --fail-above 90   # exit code 2 if a disk is more than 90% full
```

[More options](docs/development.md#for-it), or [build GigaBelly yourself](docs/development.md#running-it).

## Talk to us

Found a problem or have an idea? [Open an issue](https://github.com/getlorian/gigabelly/issues). Want to help? Start with [CONTRIBUTING.md](CONTRIBUTING.md) and the [developer notes](docs/development.md).

<br>

<div align="center">
<sub>Made by <a href="https://github.com/getlorian">Lorian</a> · <a href="LICENSE">GPL-3.0</a> · <a href="THIRD_PARTY_LICENSES.txt">Third-party licenses</a> · <a href="SECURITY.md">Security</a><br>
You may use, change and share it. If you share a changed version, share its source too, and give it its own name and mascot.</sub>
</div>
