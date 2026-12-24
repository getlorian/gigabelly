# gigabelly

**Your storage. His lunch.** Finds out what is eating your disk, and gives it back. For macOS and Windows.

[Türkçe](README.tr.md)

Belly lives on your disk and swears it wasn't him. Scan, see what is big, choose what goes. It lands in the trash and can be put back.

- **Belly Check and Belly Map**: where the space went
- **Belly Diet and Dev Calories**: caches, logs, `node_modules`, build output
- **Clone Army**: identical files and photos that look alike
- **App Buffet**: removes an app with everything it left behind (macOS)
- **Fossils, Big Boys, Weight History**: old things, large things, and how it got this way

## What it will not do

- Delete anything for good, unless you press Flush and confirm
- Touch system folders, keys such as `.ssh`, or anything on your "Hands off" list
- Go online. There is no telemetry and no account

It warns you when something is in iCloud, Dropbox, OneDrive or Google Drive, because trashing it there removes it from your other devices too. The last ten cleanups can be put back while they are still in the trash (macOS).

## Status

Early. Developed and used on macOS with Apple silicon. The Windows version is built and tested automatically but has not been used on a real machine yet. Packages are not signed.

## Build it

You need Node 20+ and [Rust](https://rustup.rs); on Windows also the Visual Studio C++ Build Tools.

```sh
npm run setup     # once
npm run dev       # run the app
npm run build     # make a package, in target/release/bundle
npm test
```

There is also `belly`, a read-only command for servers and scripts: `belly scan /srv --format json`.

The engine is Rust (`crates/core`), the window is Tauri 2 (`src-tauri`), the interface Svelte 5 (`ui`). See [CONTRIBUTING.md](CONTRIBUTING.md); more detail is in the [Turkish README](README.tr.md).

## Support

GigaBelly is free. If it gave you some space back, you can [sponsor it](https://github.com/sponsors/getlorian).

## License

[GPL-3.0](LICENSE), by [Lorian](https://github.com/getlorian). You may use, change and share it; if you share a changed version, share its source as well. Please give your version its own name and mascot, so people can tell them apart.
