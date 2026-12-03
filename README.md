# Folio – Story Studio

![Version](https://img.shields.io/badge/version-0.4.0-blue)
![Platform](https://img.shields.io/badge/platform-Windows-lightgrey)
![License](https://img.shields.io/badge/license-MIT-green)
![Rust](https://img.shields.io/badge/Rust-2021-orange)

**A quiet desktop studio for writing stories with an AI partner.**
A library, a chapter desk, a lorebook and a brainstorming chat – built as a
native Rust application (egui/eframe) for Windows.

![Folio in the Paper look](app/shots/main-paper.png)

> **Transparency:** Folio is a joint human–AI project. The idea, design,
> requirements and sign-off come from **truekry**; the code, tests and
> documentation were written by **DeepSeek V4.1 Flash** in OpenCode. That
> openness is part of the project – the full source is right here.

## What Folio is

Folio is not a word processor, and it is not a chat window. It is a desk for
prose: stories and chapters on the left, the open chapter in the middle, the AI
partner and the lorebook on the right. The AI does not write into the chapter
text; it produces a **draft** that the author accepts or discards. Nothing in
the manuscript changes unless it was explicitly accepted.

The app needs no account and no cloud. It talks to any OpenAI-compatible API –
a local model on your home network as well as a remote service. With no
endpoint configured, a demo writer steps in so you can try everything.

**Status:** version 0.4.0 – an early but usable release. The library and all
features are in place, and changes are saved automatically.

## What is new in 0.4.0

0.4.0 adds whole-chapter generation. Folio plans the chapter with the AI, then
writes it block by block until it reaches its ending.

- **One chapter on request.** Choose a title (or let the AI suggest one), an
  approximate length from 2,000 to 12,000 words, and optional steering. The
  premise, the recent chapter summaries and the lorebook travel with it.
- **Planned, not improvised.** The plan names the title, the ending the chapter
  works toward, and one beat per block. Only then does Folio write: opening,
  escalation, and a short aftermath that lands the ending.
- **Missing summaries are offered first.** If a chapter in the recent window has
  no summary, Folio asks whether to write them before starting.
- **Controlled while it runs.** Stop keeps the finished blocks, Retry continues
  at the next block, Delete removes the empty chapter and returns to the window.
  Blocks end on complete sentences; a chapter is at least 2,000 words and a
  block at least 1,000.

## Features

- **Drafts you control.** Continue writes into a coloured draft below the
  chapter; only **Accept** changes the manuscript. **Delete**, **Retry** and
  **Stop** sit right beside it.
- **A whole chapter, planned then written.** Generate chapter builds a new
  chapter from the story bible, the recent summaries and the lorebook, one block
  at a time. The ending is planned before the first sentence is written.
- **Steering and selective rewrites.** Tell the partner where the next passage
  should go — a storm, a confession, a quieter scene — or leave it empty and let
  the model decide. Select a passage and Rewrite or Elaborate replaces only
  those lines, with one paragraph of context on each side.
- **An assistant that reads this chapter.** A separate chat per chapter can
  discuss the page, propose a new summary, extract lore facts, or invent a new
  character, place or item on request. Every action waits for
  Accept/Deny/Retry; invented entries are marked **invented** in the lorebook.
- **A lorebook that keeps the story straight.** Categories, aliases, trigger
  words and pinning. Mentioned or pinned entries travel with every request, so
  the AI stops contradicting the book.
- **Memory of the whole book.** Every chapter gets its own summary. The most
  recent ones are sent in full, the older ones condense into a “story so far”
  recap, and every request carries the recap, the recent summaries and the open
  chapter. Long chapters are summarised block by block, and a stopped run keeps
  the blocks it finished.
- **Proofreading that respects the page.** Spelling and grammar are checked
  paragraph by paragraph; only exact corrections are applied. A model that
  returns advice or a rewrite leaves the paragraph untouched.
- **Export.** One PDF for the whole book with a contents page and bookmarks,
  one Word document (`.docx`), one EPUB book (`.epub`), or one text file per
  chapter. The contents is written during export as one line per chapter; page
  numbers are left to Word, OpenOffice or the reader, because pagination happens
  there.
- **Any OpenAI-compatible endpoint.** Local or remote. The lamp in the top bar
  shows whether it answers, which model it serves and its context window. With
  no endpoint, a demo writer keeps the app usable.
- **Quiet by design.** No account and no cloud. The API key is sealed to this
  machine, and one window per library keeps two copies from writing over each
  other.

## Download

The Windows build is published on the
[Releases page](../../releases/latest). It is a single portable executable –
double-click, no installation. The file is not code-signed, so Windows
SmartScreen may ask once on first start.

## Connecting your AI partner

In **Settings**:

1. Enter the **endpoint**, for example
   - LM Studio: `http://localhost:1234/v1`
   - Ollama: `http://localhost:11434/v1`
   - KoboldCpp or a llama.cpp server: the respective local address
   - a remote, OpenAI-compatible service
2. Enter the **model** (or pick one from the list the endpoint reports).
3. Optionally an **API key**, if the service requires one. Servers on your own
   network usually do not.
4. **Test connection** turns the lamp in the top bar green once a model answers.
   If the endpoint reports its context window, Folio picks it up automatically.

If the endpoint stays empty, the **demo writer** keeps writing – useful for
trying things out and for screenshots.

## Building from source

Requirements: a current stable Rust (edition 2021). Built and tested with
Rust 1.99.

```bash
cd app
cargo build --release
```

The executable ends up in `app/target/release/folio.exe`.

On Windows, `build.rs` fetches the application icon via `rc.exe` from the
Windows SDK. Without the SDK the project still builds – the executable then
carries the default icon, while the window still shows the Folio logo.

## Tests

```bash
cd app
cargo test
```

375 tests in total: 361 pass on any machine, 14 are ignored and run against a
real OpenAI-compatible endpoint via `FOLIO_LAN_URL`, and 0 fail. The ignored
tests are integration tests that need a real OpenAI-compatible endpoint or a
local test setup; they are marked `#[ignore]` so the normal run stays offline
and fast. Point them at your own endpoint and include the ignored tests:

```bash
FOLIO_LAN_URL=http://localhost:1234/v1 cargo test -- --include-ignored --test-threads=1
```

`FOLIO_LAN_MODEL` and `FOLIO_LAN_API_KEY` are optional; without a model name the
endpoint's loaded model answers. On Windows PowerShell, set the variable first
with `$env:FOLIO_LAN_URL="http://localhost:1234/v1"`. The tests use the built-in
sample story and need a model that follows instructions; they take about two
minutes. The tests cover, among other things, the SSE stream including
cancellation and continuation, the draft lifecycle, prompt composition,
lorebook matching, block-wise summaries and their merge, loading and saving
older libraries, the migration from `library.json` to `config.json` plus one
file per book, story/chapter/lore keys, and the PDF writer.

Some of these tests depend on what the model actually answers. A small local
model may occasionally return a special token or a repetition loop instead of
text; the offline suite is unaffected.

## Project layout

```text
app/
├── src/
│   ├── app/        window: top bar, library, editor, right column,
│   │               dialogs and the stateful actions
│   ├── ai/         prompts, endpoint, streaming, lore suggestions, proofreading,
│   │               budgets and the demo writer
│   ├── model/      library, story/chapter/draft, settings, keys,
│   │               store (config.json, one file per book), the sealed API key,
│   │               the one-instance guard, export
│   ├── pdf/        small PDF writer without external dependencies
│   ├── theme.rs    three looks (White, Paper, Corpo)
│   ├── fonts.rs    system fonts
│   ├── folder.rs   open a folder in Explorer
│   └── main.rs     startup, window, icon
├── assets/         icons and the Windows resource file
├── tools/          make_icon.py
├── shots/          screenshots
├── build.rs        icon and version data in the executable
├── Cargo.toml
└── Cargo.lock
```

Every submodule brings its own `impl` block for the window state and reaches
the shared types through `use super::*;`. That keeps a change local to one
place.

## Data and privacy

- Settings live in `%APPDATA%\Folio\config.json`; every book has its own file in
  `%APPDATA%\Folio\stories\<key>.json` (on Linux/macOS: `~/.folio/`).
- An older single `library.json` is converted once on start. The old file is
  kept as `library.json.migrated-*` next to the new layout.
- These files are readable JSON: the endpoint address, the model name, the
  prompts and every other setting can be read and edited. **Only the API key is
  sealed**: it is stored as `api_key_sealed` and bound to this machine, this
  account and the `secrets.pepper` file next to the config. A copied
  `config.json` opens on no other machine; keep `secrets.pepper` with it, or the
  key must be entered again. This protects the file at rest, not against
  malware running as you.
- Folio sends no telemetry. Network traffic goes only to the configured
  endpoint.
- If a book file cannot be read, Folio sets it aside as `*.broken-*` and keeps
  loading the other books. A broken `config.json` is handled the same way and
  replaced with defaults or the migrated settings.

## Screenshots

| Draft below the chapter | Summary in the side panel |
| --- | --- |
| ![Draft](app/shots/draft-paper.png) | ![Summary](app/shots/summary-paper.png) |

| Chapter generation | Missing summaries |
| --- | --- |
| ![Generate chapter](app/shots/generate-paper.png) | ![Missing summaries](app/shots/missing-summaries-paper.png) |

| Prompt layouts | Lore proposal |
| --- | --- |
| ![Prompt layouts](app/shots/prompt-layout-paper.png) | ![Lore](app/shots/lore-proposal-paper.png) |

| Assistant: lore facts | Assistant: invented character |
| --- | --- |
| ![Lore card](app/shots/assistant-lore-paper.png) | ![Invent card](app/shots/assistant-invent-paper.png) |

| White look | Corpo look |
| --- | --- |
| ![White](app/shots/main-white.png) | ![Corpo](app/shots/main-corpo.png) |

More images are in `app/shots/`, among them `settings-paper.png`,
`prompts-paper.png`, `prompt-layout-paper.png`, `lore-paper.png`,
`export-paper.png`, `trash-paper.png`, `proofread-paper.png`,
`generate-paper.png` and `steering-paper.png`.

## Origin and authors

Folio is an example of how far human direction and AI code can come together –
and where the line stays.

- **truekry** – idea, design, requirements, choice of features, tests and
  sign-off. Every decision about what the app should do and what is good enough
  came from here.
- **DeepSeek V4.1 Flash** – code, tests and documentation, written together
  with the author in OpenCode. That includes the move from one large file to
  today's module layout, the bug hunt with regression tests, the block-wise
  summaries and the split storage with story keys.

The source is deliberately not hidden as "generated by an AI": the modules are
commented, the tests are readable, and anyone who wants to work on this should
be able to do so with the full picture.

## License

MIT – see [`LICENSE`](LICENSE).

