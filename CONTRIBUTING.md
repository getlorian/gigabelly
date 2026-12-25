# Contributing

Issues and pull requests are welcome, in English or Turkish.

```sh
npm run setup     # once
npm run dev       # the app
npm run ui        # only the interface, in a browser, with made-up data
npm test          # everything that has to pass
```

GigaBelly moves people's files. These are not up for discussion:

1. Nothing is deleted for good except by "Flush", which asks first.
2. The interface never sends a path to be removed, only numbers from a scan and the token of a confirmed plan.
3. Every path passes `guard.rs` when the plan is made and again right before it is moved.
4. A cleanup rule needs evidence besides a folder name: `target` counts only next to a `Cargo.toml`.
5. No telemetry. The only network access is in `src-tauri/src/update.rs`: it reads the latest version number, and downloads that version only when the user clicks Update.

A change to `guard.rs`, `rules.rs`, `diet.rs`, `undo.rs`, `erase.rs`, `relocate.rs` or `apps.rs` needs a test.

Every text exists in English and Turkish (`ui/src/lib/i18n.ts`, for the HTML report `crates/core/src/report.rs`). Everything that opens or closes is animated through `ui/src/lib/motion.ts`. Belly has no mouth, and its eyes never change shape.

## Code style

- Comments are short, plain technical English. They state what the code cannot: reasons, units, invariants and platform quirks. A comment that repeats the code is removed.
- Humor belongs in the interface texts, not in the source.
- Commit subjects are plain and imperative, such as "Fix undo after a renamed folder".

By contributing you agree that your work is published under the GPL-3.0, like the rest.
