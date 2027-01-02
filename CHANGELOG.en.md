# Release notes

Newest version first. Each entry says what was added, what was fixed and what has not been tried yet. Versions before 0.13 are described [in Turkish](CHANGELOG.md).

## 0.15.0 (2 January 2027)

Packages: `GigaBelly_0.15.0_universal.dmg` and `belly_0.15.0_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.15.0_x64-setup.exe` and `belly_0.15.0_windows.zip`, not signed. For Linux `belly_0.15.0_linux_x86_64.tar.gz` and `belly_0.15.0_linux_aarch64.tar.gz`, only the `belly` command

**Added**
- A "Health" tab in the Clean up section: whether the disk reports problems, how worn it is and how many hours it has run, how much of its original capacity the battery still has, and whether Time Machine or File History is on. It reads only what the system tells without admin rights and says "not known" for the rest
- A warning on the start page if the disk expects to fail. With "Keep an eye on the disk" turned on, a notification tells you once while the window is closed, and also if the last backup is more than 30 days old
- The start page says why the disk filled up: how much was added since the scan about a week ago and what grew most. A click on the name opens it in the map
- A "Forgotten" tab in the Clean up section: files and folders that have been in the download folder for 3 months, 6 months or a year, and old screenshots on the desktop and in Pictures. New downloads with an old date are left out, and nothing is selected for you. Screenshots in subfolders are left alone
- An "At startup" tab in the Apps section: apps and background parts that start on their own with the computer, with a button to the settings where they can be turned off. GigaBelly does not turn off anything itself. macOS does not tell everything without an administrator, so the list can be incomplete
- A "Summary card" on the achievements page: a picture to share that shows how much you cleaned up, without file names. Counting by year starts with this version, anything older is part of the total
- A widget for the desktop and Notification Center on the Mac: it shows how much space is left, and Belly swells as the disk fills up. It comes in small and medium, and the medium one also says how the disk is doing. It uses the language of macOS and updates by itself, but after a cleanup the new number can take a while to appear
- Junk files also finds the packages Flutter and Dart downloaded and the system files of Android emulators. The emulator systems are under what to check first, because an emulator that uses them does not start until they are downloaded again

**Changed**
- The menu has 5 sections instead of 13 pages: Clean up, Files, Apps, Trash and Settings. The other pages are tabs inside them, none was removed
- Pages and buttons have one plain name: "Move to trash" instead of "Make him spit it out", "Empty trash" instead of "Flush", "Safe to remove" instead of "Rebuilds itself". The "Feature names" setting is gone
- Developer leftovers are a part of "Junk files" and only appear if there are any. What you remove from the list on the start page now counts towards the developer achievements too
- The start page shows only the total, what can be cleaned up and the trash. File types and the biggest files are under "Details". The first start has a single button, with the other choices under "Scan somewhere else"
- The trash can be emptied right after a cleanup. It still asks before erasing for good, and if the trash holds other things too, only what was removed here is preselected
- The start page first says how the disk is doing ("You have enough space", "Your disk is almost full") and what that means. The numbers are below
- "Free up space" sums up what goes in two lines instead of listing every kind of file. The full list is under "Details"
- After a cleanup and after emptying the trash, the app says roughly how many photos, songs or hours of video fit into the space
- On a Mac, a picture shows how to turn on Full Disk Access
- On Windows, files and folders in the temp folder that hold documents or photos are no longer suggested. They may be attachments that were opened from a mail and changed there
- Turning off Belly's comments is enough for the "Fun police" achievement

**Fixed**
- On Windows, `winget uninstall --silent` opened the uninstaller window instead of removing the app quietly
- A cleanup on an external disk could not always be undone after the disk was unplugged and connected again, and its record was deleted while the disk was away. The record now waits for the disk. Records from earlier versions lack the id of the disk, so those may still fail
- The warning about unsent git work missed commits without a branch (detached HEAD), worktrees and submodules
- A cleanup started during a search for duplicates or similar photos waited until the search was over. It now stops the search
- After a search was stopped, the last copy was not protected in the groups still on screen
- On exFAT and FAT disks the trash could not be counted and always seemed to hold other files too
- The list of installed apps on Windows named `gigabelly` as the publisher, it now says Lorian

**Not tried yet**
- The widget was tried on a desktop, but not on versions before macOS 27 and not from a signed package

## 0.14.1 (28 December 2026)

Packages: `GigaBelly_0.14.1_universal.dmg` and `belly_0.14.1_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.14.1_x64-setup.exe` and `belly_0.14.1_windows.zip`, not signed. For Linux `belly_0.14.1_linux_x86_64.tar.gz` and `belly_0.14.1_linux_aarch64.tar.gz`, only the `belly` command

**Added**
- A welcome page the first time you open the app. Belly drops in, eats a pile of files and spits them out again, and you pick a theme and a language. If "reduce motion" is on, he just stands there

**Fixed**
- The update button could say 0.13.4 and then install 0.14.0, because it showed the version from the last daily check. It now shows the number once the download starts

**Not tried yet**
- The new update button with a real update
- The welcome page on Windows

## 0.14.0 (28 December 2026)

Packages: `GigaBelly_0.14.0_universal.dmg` and `belly_0.14.0_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.14.0_x64-setup.exe` and `belly_0.14.0_windows.zip`, not signed. For Linux `belly_0.14.0_linux_x86_64.tar.gz` and `belly_0.14.0_linux_aarch64.tar.gz`, only the `belly` command

**Added**
- The confirmation warns if a folder holds a git project with changes or commits that were not sent to a server, and names the project
- The confirmation also warns about photo libraries and the data of Messages, Mail, Signal, WhatsApp, Outlook, Thunderbird, Notes, Reminders, Contacts and Calendar
- Closing the app during a cleanup or a move to another disk asks first. "Stop and quit" finishes the current item and then quits
- Dev Calories finds the `.build` folders of Swift, the `build` folders of Flutter and the build folders of CMake
- The app writes starts, error codes and crashes to a small log on the computer. It holds no file names and is not sent anywhere. "Report a problem" copies its last lines
- These release notes in English

**Changed**
- Clone Army leaves out app data, software projects, hidden folders and iPhone backups. The copies there are needed, and "Select the extra copies" selected them too. iCloud Drive and other cloud folders are still searched
- Browsers downloaded by Playwright, Puppeteer and Cypress are now under "Check first". They do not come back by themselves
- Single files inside virtual machines of Parallels, VMware and UTM, Lightroom libraries and iPhone backups can no longer be removed, only the whole thing
- No cleanup or undo can start while the trash is being emptied. Anything moved to the trash meanwhile could have been erased too

**Fixed**
- Selecting one copy in Clone Army and the folder with the other copy on the map could move both to the trash
- Hiding and reopening the window during a search for duplicates or similar photos froze the app until the search was done
- If a cleanup was cut off, what it had moved so far was missing from the undo list
- If a move to another disk was cut off, an unfinished copy stayed on that disk. It is now removed at the next start

**Not tried yet**
- Quitting, cutting off and undoing were tried on the Mac with the real app and made-up files. The warnings other than the one about git were not tried with real data
- Blocking a cleanup while the trash is being emptied was not tried by hand
- On Windows only the automatic tests were run. Updating from within the app has not been tried there yet either

## 0.13.4 (27 December 2026)

Packages: `GigaBelly_0.13.4_universal.dmg` and `belly_0.13.4_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.13.4_x64-setup.exe` and `belly_0.13.4_windows.zip`, not signed. For Linux `belly_0.13.4_linux_x86_64.tar.gz` and `belly_0.13.4_linux_aarch64.tar.gz`, only the `belly` command. 0.13.3 was not released

**Changed**
- The icon next to the clock on Windows is now an orange Belly. It was plain black or white before

**Fixed**
- The small window that opens from this icon looked gray on Windows. Its color came from the desktop behind it, and it was plain gray with transparency turned off. The app now draws the color of the glass itself

**Not tried yet**
- The new icon and the small window were tried by hand on Windows. Updating from within the app has not been tried on Windows yet

## 0.13.2 (26 December 2026)

Packages: `GigaBelly_0.13.2_universal.dmg` and `belly_0.13.2_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.13.2_x64-setup.exe` and `belly_0.13.2_windows.zip`, not signed. For Linux `belly_0.13.2_linux_x86_64.tar.gz` and `belly_0.13.2_linux_aarch64.tar.gz`, only the `belly` command

**Added**
- The confirmation warns if a selected folder holds a password vault (`.kdbx`, `.opvault`, `.agilekeychain`) or a `wallet.dat`, and names the file. Before, it warned only if the file itself was selected
- Dev Calories finds the git cache of Cargo, downloaded Gradle versions, Conda environments and packages, and Rust toolchains. Conda packages and Rust toolchains are shown for information only, because they have to be removed with their own tools
- While items move to the trash, Belly carries them to the bin. Below are the size moved, the number of the item and its name
- Items that could not be moved are shown at the end with their size and the reason, and can be tried again from there. The cleanup list has a section for them too
- While it empties the trash, The Toilet shows how much is left and the time spent, and afterwards how much was erased and what is still in the trash
- The `belly` command is also packaged for Windows and Linux
- The Mac app can also be installed with Homebrew

**Changed**
- `__pycache__` folders inside Conda installations are no longer offered as build output

**Fixed**
- The green box also counted items that could not be moved at that moment: the folder of a running program, items that had just failed to move, and items removed elsewhere since the scan. After a cleanup it therefore offered the same amount again
- On the Mac, an error appeared if emptying the trash took longer than two minutes, although Finder was still erasing

**Not tried yet**
- The screens for moving and emptying were tried in the preview with made-up data, not with a real, large trash or with emptying that takes longer than two minutes
- The new rules were tried with made-up folders, not with a real Conda installation

## 0.13.1 (25 December 2026)

Packages: `GigaBelly_0.13.1_universal.dmg` and `belly_0.13.1_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.13.1_x64-setup.exe`, not signed

**Added**
- The confirmation points out a browser profile, password manager or crypto wallet that is about to go to the trash: once the trash is emptied, it is gone for good. Caches inside a profile do not cause a warning
- The README shows screenshots of the app

**Changed**
- The New Year show no longer gets in the way of the first scan of a new user. It plays at the first start after a scan. It runs every year and shows that year

**Fixed**
- The buttons of a confirmation taller than the screen could not be reached. It now scrolls

**Not tried yet**
- The warning about sensitive data was tried in the preview with made-up data, and finding the places with an automatic test. It was not tried with a real browser profile
- Password vault files (`.kdbx`) inside another folder are not searched for. The warning appears only if the file itself is selected

## 0.13.0 (25 December 2026)

Packages: `GigaBelly_0.13.0_universal.dmg` and `belly_0.13.0_macos.zip` (Apple silicon and Intel), both signed and notarized by Apple. For Windows `GigaBelly_0.13.0_x64-setup.exe`, not signed

**Added**
- App Buffet shows games installed by a store with their real size, and has that store remove them. Steam and Epic Games on the Mac, Epic Games on Windows, where Steam games were already listed. It asks first, says that the files do not go to the trash, and shows the shortcut that is left once the game is gone
- If a place that was cleaned before has filled up again, Belly Diet, Dev Calories and the cleanup list show the date of the last cleanup and how much came back
- "Scan with GigaBelly" in the context menu of a folder or disk in Finder and Windows Explorer
- Clicking the icon in the menu bar (next to the clock on Windows) opens a small glass window (Liquid Glass on macOS 26, Acrylic on Windows): free space, what can go right away, the three places that grew most, and shortcuts. "Scan" scans there without opening the main window. The menu is on the right click. After five minutes without use the window is removed from memory
- Clicking a notification opens the page it is about. When the disk is full, the notification also says how much can go right away
- The amount waiting in the trash is shown on the main page, in the small window and in the notification about a full disk. The cleanup list now counts the whole trash and not only what GigaBelly put there
- **An Update button.** One click downloads the new version, checks its signature, installs it and reopens the app. It waits for a running scan, cleanup or move. If the update cannot be installed, the old version stays and the download page is offered
- **Where is the difference?** If the total of the scan does not match what the disk reports as used, the main page explains it line by line: copies counted twice, space the scan could not see or did not cover, and space the system clears when needed
- The list of selected files opens from the bar at the bottom, and files can be taken out one by one

**Changed**
- The selection is kept when changing the page or folder. Files from several pages can go to the trash at once. One of the copies still always stays
- The notification about a full disk comes again if it gets worse: at 95% and with less than 5 GB left
- The icon in the menu bar is a Belly in one color that matches the other icons of the system. On Windows it is black or white to suit the taskbar
- Notifications use the current notification system of the platform. The Mac asks for permission once if "Keep an eye on the disk" is on

**Fixed**
- Caches of JetBrains and Android Studio were listed under "Rebuilds itself" and preselected. They hold a local history that does not come back, so they are now under "Check first". The same goes for the Python environments of Poetry
- Files in the trash appeared again in Big Boys, in the search and in suggestions. After a cleanup the trash was shown as what grew most
- Files that had just arrived but carry an old date appeared in Fossil Museum and in the suggestions for old files. What arrived in the last 90 days is no longer listed
- Some programs, such as Blender, had no icon in App Buffet on Windows. If the entry of a program has no icon, the record of Windows Installer, the shortcut in the Start menu and the folder of the program are now used too
- Steam games on the Mac were shown with the icon of Steam. They now have their own icon, or else their cover from Steam

**Not tried yet**
- 0.12.9 and earlier have no Update button, so this version has to be installed by hand
- The update was not tried with a real GitHub release or on Windows
- The new selection bar and the trash line were tried only in a browser with made-up data
- Not tried by removing a real Steam game
- Epic Games was not tried with a real installation
- Notifications and the page they open were not tried in the signed package
- The icons, context menu, small window and notifications on Windows were not tried on a real computer
