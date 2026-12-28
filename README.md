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

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/map-dark-en.webp"><img src="docs/map-en.webp" alt="Belly Map: folders as circles, the largest one in orange, with a list of sizes next to it"></picture>

<table>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/diet-dark-en.webp"><img src="docs/diet-en.webp" alt="Belly Diet: caches and logs that rebuild themselves, and old installers and iPhone backups to check first"></picture></td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/confirm-dark-en.webp"><img src="docs/confirm-en.webp" alt="The confirmation lists three files, 130 GB in total, and asks whether to move them to the trash"></picture></td>
  </tr>
  <tr>
    <td valign="top">What rebuilds itself is kept apart from what only you can judge.</td>
    <td valign="top">You see every file before it goes.</td>
  </tr>
</table>

<table>
  <tr>
    <td width="50%"><img src="docs/check-en.webp" alt="The overview in the light theme: 735 GB used, a bar with the file types and a green box with 120 GB that can be cleaned up"></td>
    <td width="50%"><img src="docs/check-dark-en.webp" alt="The same overview in the dark theme"></td>
  </tr>
  <tr>
    <td valign="top"><b>Light</b></td>
    <td valign="top"><b>Dark</b></td>
  </tr>
</table>

It follows your system. You can also pick one in the settings.

## What's on the menu

| Page | What you get |
|---|---|
| **Belly Map** | See at a glance where your space went |
| **Big Boys** | Your heaviest files, in one list |
| **Belly Diet** | Caches, logs and old installers you can throw away |
| **Clone Army** | Identical files, and photos that look alike |
| **Fossil Museum** | Big files you haven't changed in years |
| **App Buffet** | Removes an app together with what it left behind |
| **Dev Calories** | For developers: `node_modules`, build output, package caches |
| **Weight History** | What grew since last time |

Need 20 GB right now? Say so, and Belly makes a list. Want to keep it, just not here? Belly moves it to another disk.

Rather have plain names and no jokes? Both can be changed in the settings. Belly will try to understand.

## Your files are safe with him

He eats everything, but he has manners.

- **Trash first.** Files are only deleted for good when you press Flush and confirm.
- **System files are off limits.** So are your keys and everything on your own "Hands off" list.
- **One copy always stays** when you clean up duplicates.
- **He warns you about what can't be replaced.** Browser profiles, password managers and crypto wallets he recognizes are pointed out before you confirm.
- **He warns you about the cloud.** Removing something from iCloud, Dropbox, OneDrive or Google Drive also removes it from your other devices. You are told before you confirm.
- **What's on your disk stays between you two.** No tracking. The app goes online for one thing only: its own updates. It asks GitHub once a day whether there is a newer version, which you can turn off, and downloads it only when you click Update.

## Get GigaBelly

Download it from [Releases](https://github.com/getlorian/gigabelly/releases/latest):

- **Mac** (macOS 12 or later, Apple silicon and Intel): the `.dmg` file. Drag GigaBelly to Applications. Or with [Homebrew](https://brew.sh): `brew install --cask getlorian/tap/gigabelly`
- **Windows** (beta): the `.exe` file. Run it to install.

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
