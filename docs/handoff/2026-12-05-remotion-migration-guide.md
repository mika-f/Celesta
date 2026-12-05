# Remotion-to-Celesta migration guide

## Specification

Give readers coming from Remotion a runnable first scene and explain both the
frame APIs they can keep and the browser rendering features they must replace.
Publish equivalent English and Japanese docs chapters. Cite VERSUS as a
historical, scene-specific comparison and leave interpretation of Remotion's
license terms to the reader's team.

## Implementation

- Added `/en/docs/remotion-migration/` and `/ja/docs/remotion-migration/`
  using Makit's numeric-prefix navigation. Both chapters include
  `packages/website/examples/remotion-migration.tsx`.
- Mappings are based on `packages/react/src`, the helpers in
  `packages/layout/src/layout.ts`, and the CLI in `crates/exporter/src/cli.rs`.
  Relative asset paths follow the React entry file. The HTML/CSS table lists
  replacements, not browser compatibility.
- VERSUS data comes from `examples/versus/README.md`,
  `bench/results.json`, and `bench/loop.json`; the comparison uses NEBULA,
  not the 82-second VERSUS presentation. The exact Celesta binary build
  revision was not recorded.
- The first-video link points to the localized Markdown in the pinned head
  of [#958](https://github.com/celesta-studio/Celesta/pull/958), so it works
  while that guide is not yet on the website. The migration chapter uses
  prefix `06-` to leave `05-` free for that guide; keep both slugs in the
  content test when both PRs land. The Zenn draft is supplied separately and
  is not published.

## Checks

- `pnpm --dir packages/website check`: no issues; Makit emitted SEO,
  navigation and link warnings (the new chapters have the same missing-OGP
  warning as the other docs).
- `pnpm --dir packages/website test`: 9 files, 57 tests passed.
- `pnpm --dir packages/react run codegen --locked` and
  `pnpm --dir packages/website build`: 66 pages across two locales.
- `pnpm run build:runtime` and `pnpm --dir packages/website check:examples`:
  the included example type-checks.
- The Node runtime inspector evaluated frames 14, 15, 30, 45 and 149. The
  title was absent at 14, then had opacity 0, 0.5, 1 and 1, respectively.
  This evaluates the scene model; it does not test desktop MP4 export.
- Rendered both built pages in Chrome and checked the localized sidebar,
  TSX and shell examples, and all three tables visually. Captured full-page
  Japanese and English screenshots.
