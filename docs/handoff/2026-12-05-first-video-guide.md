# First-video guide and pilot record (2026-12-05)

## Scope

Add a Japanese and English first-video chapter for the Celesta v0.11.0
desktop release and a Japanese record sheet for observing first-time users.
The guides are in Getting started and linked from each docs index. The
record sheet in `docs/first-video-tester-record.md` stays out of site navigation.
README, landing pages, repository metadata, and campaign materials are out
of scope.

## Workflow

Use the Apple silicon DMG or Windows x64 installer from v0.11.0, then
create the `dialogue` template (displayed as **キャラクター会話**).
`film.tsx` is the composition Celesta opens; its `script` project property
points to `script.json`, where the first line's `text` is edited. The
template includes its portraits and loads its font from Google Fonts. It
needs no external media or speech tools for the first export. For an
optional follow-up, add a WAV exported by the local VOICEVOX app as the
same line's `voice`. The template already supports this without the plugin;
the guide links to the plugin docs for direct synthesis.

## Checks

- `pnpm --dir packages/website check`: no issues, 115 warnings (including
  missing OGP images, consistent with other docs chapters).
- `pnpm --dir packages/website test`: 9 files, 57 tests passed. The
  chapter and link checks include both new pages.
- `pnpm --dir packages/react run codegen --locked` followed by
  `pnpm --dir packages/website build`: built 66 pages across two locales,
  including `/en/docs/first-video/` and `/ja/docs/first-video/`.
- Using the Linux x64 v0.11.0 release, `celesta templates` listed
  `dialogue`. `celesta init first-video --template dialogue`, editing
  `script.json`, and exporting `film.tsx` with the release's x264 plugin
  produced a 22.3-second 1920×1080 H.264 MP4 with no audio stream; the SRT
  contained the edited first line. A one-second export of the same
  line with a synthetic PCM WAV at `assets/voices/001.wav` produced
  H.264 and AAC and retained the edited caption.

The macOS and Windows installer/UI paths were checked against release assets,
source, and existing docs, not run on those platforms. VOICEVOX itself and
the built website's appearance were not tested visually.
