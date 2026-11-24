# Content plugins

Plugins add components Celesta does not ship: layers a plugin's own program
draws (such as `@celesta-plugin/flag`) or component libraries such as a
speech channel (`@celesta-plugin/beep-voice`). They are new and may change.

## Using one

- Import its components as `@celesta-plugin/<id>`. Never `npm install` it:
  the runtime finds the plugin's folder and bundles its module into the
  entry.
- Celesta finds plugins, first of an id winning, in: each `--plugin-dir`
  (`Celesta-export`), each folder of `CELESTA_PLUGIN_PATH` (`;` on Windows,
  `:` elsewhere; absolute paths only, relative ones are skipped), the user's
  plugin folder (`%APPDATA%\Celesta\plugins`,
  `~/Library/Application Support/Celesta/plugins`, or
  `$XDG_DATA_HOME/celesta/plugins` / `~/.local/share/celesta/plugins`),
  folders the user added in the app's Plugins tab, and the folder bundled
  with Celesta; the app also searches a trusted project's own folders after
  `CELESTA_PLUGIN_PATH`. A folder is a plugin
  (it has `celesta-plugin.json`) or holds several. On Unix, a plugin from
  anywhere but `--plugin-dir` and `CELESTA_PLUGIN_PATH` that other users
  can write to (any file in it) is skipped.
- The app looks again each time a project opens and on File > Reload
  Plugins; skipped plugins show in its Problems tab. Its Plugins tab lists
  every plugin with its source and state, and lets the user allow, turn
  off, and add folders of plugins (kept in their `settings.json`). A plugin
  turned off there does not run in `Celesta-export` either, and gives way
  to the next plugin with its id (turning off a user-folder copy goes back
  to the bundled one); a plugin waiting for approval does not give way.
- A plugin whose manifest lists `components` offers them in the app's Add
  menu; the app writes the element with its `@celesta-plugin/<id>` import.
  Code written by hand works the same. A component that takes a model file
  (such as `<Vrm>`) accepts only the file types it lists and is drawn at
  its manifest's aspect.
- The app asks the user to trust a project folder before it evaluates
  anything in it (remembered only when the root holds
  `celesta.config.json`, which `--init` writes; a project inside it with
  its own file is asked about separately), and to allow each plugin from
  the user's folder, an added folder, or a project (again
  when its manifest or a file the manifest names changes). Until allowed, a
  plugin does not run: an entry importing it opens in the app with its
  components drawing nothing (missing layers are expected, not a bug in the
  entry), and calling its other exports throws "waits for your approval";
  Problems says it is waiting. Only the user can answer: tell them to,
  rather than working around it. `Celesta-export` and MCP do not ask, but
  follow the app's choices: a plugin from the user's folder or an added
  folder that the app has not allowed as it is now is skipped, and an entry
  importing it fails with `plugin "<id>" waits for your approval in the
  Celesta app`. Ask the user to allow it in the app. Only when the user
  asks you to run it without the app's approval: pass `--allow-plugin <id>`
  or `--plugin-dir` to `Celesta-export`; MCP takes neither, so the user
  puts the folder in the server's `CELESTA_PLUGIN_PATH`. Plugins named with `--plugin-dir`
  or `CELESTA_PLUGIN_PATH`, and the bundled ones, are not asked about.
- A project may list its own plugin folders in `celesta.config.json` at its
  root: `{ "plugins": { "paths": ["./plugins"] } }`, relative and inside
  the project. Only the app searches these folders (after trust); give
  `Celesta-export` the same folders with `--plugin-dir`.
- Check and export with the folder named:

  ```sh
  Celesta-export --json --react film.tsx --frames 0,60 /tmp/celesta-check.png --plugin-dir <plugins>
  CELESTA_PLUGIN_PATH=<plugins> node <this skill>/scripts/inspect.mjs film.tsx --frames 0
  ```

  `inspect.mjs` lists a plugin layer as `plugin <id> at <time> s` with its
  assets (checked like other media) and `data`; only a rendered frame shows
  what it draws.
- Plugin layers draw in the app's preview and `Celesta-export` only, not in
  `@celesta.studio/web`.
- The usual rules hold: props must depend only on the frame, and async work
  (a speech channel's synthesis) goes in `prepare()`.
- `.celesta/plugins/<id>/index.d.ts` holds each plugin's declarations for
  type-checking, refreshed with the rest of `.celesta/` (in the app, a
  trusted project's own plugins and plugins waiting for approval too).

## Registry plugins

- A project can depend on plugins from Celesta's plugin registry instead
  of folders. They are declared in `celesta.config.json` at the project
  root, `{ "plugins": { "dependencies": { "acme.charts": "1.2" } } }`
  (Cargo requirements: `"1.2"` is `^1.2`, `"=1.2.3"` one version), with
  optional `"targets"` (`macos-aarch64`, `windows-x86_64`,
  `linux-x86_64`, `any`; those three by default). `celesta.lock` beside it
  pins each version and its hashes and the Celesta version it was resolved
  with; it is committed and never edited by hand. Compositions import a
  registry plugin as `@celesta-plugin/<id>` like any other.
- A dependency may also be a plugin in one of the project's own folders
  (`plugins.paths`), such as a sample built into `./plugins`: when
  `celesta plugin install`/`update` locks the project, a plugin there
  whose version meets the requirement is locked from its folder under the
  lock's `local` key (`{ "path": "plugins/flag", "version": "0.1.0" }`,
  no hashes), without the registry, and wins over a registry plugin of
  the same id. Nothing is downloaded for it: the folder must be built on
  each computer. It is still a project plugin, so it waits for the user's
  approval in the app; `Celesta-export` and MCP find it in its folder
  without `--plugin-dir` and run it once allowed (the app's Plugins tab,
  or `--allow-plugin <id>`). A dependency neither the registry nor a
  project folder has fails with `<id> is not in the registry, and …`,
  naming what the folders hold. After the plugin is rebuilt at another
  version, `celesta plugin install` locks the new one; a folder that does
  not exist yet (unbuilt) holds nothing and does not stop the registry's
  dependencies from installing; a plugin the lock already takes from it
  stays locked from it, not from the registry.
- The `celesta` command manages them: `Celesta-cli` beside
  `Celesta-export` in the packages (`Celesta-cli.exe` on Windows),
  `celesta` in the Linux image, `cargo run -p celesta-cli --` in a source
  checkout. It works on the project of the current folder (the nearest
  ancestor with `celesta.config.json`) or `--project <folder>`; results on
  stdout, `celesta: warning: …`/`celesta: error: …` on stderr, exit 0, 1
  on failure, 2 on bad arguments. `celesta plugin --help` lists:
  `search <text>`, `info <id>`, `add <id>[@<req>] [--pin]`,
  `remove <id>`, `install [--locked] [--offline]`,
  `install --global <id>[@<req>]` (a plugin for every project; media
  plugins, and what the desktop app uses since it does not read the lock),
  `update [<id>]`, `list`, `audit`, `gc [--dry-run]`.
- Use them only for what the user asked: `add` when they want a registry
  plugin in the project (it writes the config, the lock, and downloads;
  on failure both files stay as they were), `update` when they want newer
  versions. Never edit `celesta.lock`, and do not delete it to get past an
  error. `add` refuses a media plugin: install it with
  `install --global <id>`, or `add <id> --pin` to lock it to one project.
  A requirement (Cargo semantics) matches a pre-release only when it names
  one, so `add`/`install --global` without one skip pre-releases; on
  `only pre-releases match; ask for <id>@<version>`, retry with that
  spec only if the user wants the pre-release.
- Before exporting or inspecting a project with
  `plugins.dependencies`, make sure its plugins are downloaded: run
  `celesta plugin install`, or `celesta plugin install --locked` to use
  the committed lock exactly (CI). `Celesta-export` and MCP read the lock
  (whether or not the app trusts the project) but never write it or
  download; an unsatisfied lock fails the export with
  `plugins_unsatisfied` (see [Errors](#errors)). A `--plugin-dir` or
  `CELESTA_PLUGIN_PATH` copy of a locked id runs instead of the locked
  version; when the locked version could not have run, the export goes on
  with that copy and a warning instead of failing. A locked version with no
  build for this computer is not a failure either: it is skipped with a
  warning (`the project locks <id> <version>, which has no build for
  <host>; another copy of <id> is used if one is installed`), and another
  copy of the id, such as a global one, runs. A locked version the user
  turned off in the app gives way the same way, with the warning `the
  project locks <id> <version>, which is turned off in your settings; …`.
  The desktop app reads the lock of a project it trusts, so its preview
  and exports run the locked versions.
- The desktop app does what `celesta plugin` does: Find plugins… in the
  Plugins tab opens a page to search the registry and to install a media
  plugin, add a plugin to the project, or pin a media plugin; the tab updates
  and removes. A project whose lock is not downloaded asks to download it
  when opened. Its Include pre-releases checkbox is on when Celesta itself is
  a pre-release (every first-party plugin is one today), off otherwise.
- The official registry is `https://registry.celesta.studio`; Celesta
  verifies its signed files with a key built into Celesta. When it cannot be
  reached, `search`, `info`, `add`, `update`, `install --global`, and an
  `install` that must resolve or download fail with `could not fetch …`.
  Tell the user; do not try to work around it. `remove`, `list`, `audit`
  (against what was fetched before), `gc`, and `install` of a lock whose
  plugins are already downloaded still work.
- Warnings to relay, not silence: the advisory list is missing or `… days
  old` (more than 7; a run online fetches a new one, waiting at most
  3 seconds), a version is deprecated (with its replacement) or yanked.
  A plugin version under a security advisory does not run anywhere; a
  project that locks one fails `install` (`` <id> <version> is blocked by
  advisory <advisory>; run `celesta plugin update <id>` ``) and the export,
  even when it is downloaded. `celesta plugin audit` lists them and exits 1
  when one is blocked, no longer distributed, or cannot launch. Audit
  checks startup for enabled, verified registry-store executables, without
  running plugins blocked by an advisory. It prints `no problems
  found in what could be checked` when it could not reach a plugin's
  listing.
- For scripts, use `celesta plugin list --json`, `install --json`
  (including locked, offline, or global installs), or `audit --json`.
  Read the one stdout report's `plugins` for scope, id, version and
  status, and branch on `error.code`, not `error.message`. On a failed
  install (exit 1), `lockfile: "written"` means `celesta.lock` was
  already saved. Audit entries include coded findings;
  `listingChecked: false` means the listing could not be checked.
  `launchChecked: false` means startup was not checked.
  Relay the `hint` and startup error in any `plugin_launch_failed` finding.
  Warnings stay on stderr; exit codes are
  0 for success, 1 for failure, and 2 for usage errors.

## Media plugins

- Celesta links no codec: video and audio files are probed, decoded,
  encoded, and muxed by media plugins (`"roles": ["media"]` and
  `"protocol": 2` in the manifest, an optional `name` for the display name the
  export page shows beside a component (the `id` when absent), and their
  components under `media`:
  `decoders` (`id`, `name`, `extensions`), `videoEncoders` and
  `audioEncoders` (`id`, `name`, `codecs`, and a video encoder's
  `inputFormats`), and `muxers` (`id`, `name`, `extensions`, `video`,
  `audio`, `defaultVideo`, `defaultAudio`, `trimsLeadingAudio`), and an
  optional whole-number `priority` (0 when absent; the bundled `ffmpeg`
  has 1) that ranks it among plugins of the same origin, higher first; a
  component is `<plugin>/<id>`, such as `ffmpeg-x264/libx264`). The app's packages
  bundle only `ffmpeg` among the FFmpeg variants (standard LGPL: decoder,
  ProRes, VP9, AAC, Opus, PCM, MP4/MOV/WebM muxers; linked with zlib and the
  BSD-licensed libopus and libvpx). `ffmpeg-x264` (GPL: H.264 with libx264) is
  the one separate native ZIP download on the matching GitHub release:
  `Celesta-plugin-ffmpeg-x264-<version>-<os>-<arch>.zip`; extract
  and copy the entire plugin folder into the user plugin folder, reload and
  allow it in the app (or CLI `--allow-plugin ffmpeg-x264`, `--plugin-dir`).
  Libraries and notices are included, so no separate FFmpeg install is needed.
  Linux x64 ZIPs after 0.10.0 need glibc 2.35+ (Ubuntu 22.04, Debian 12 or
  later); 0.10.0's need glibc 2.38.
  The standard package exports ProRes/MOV and WebM (VP9 with alpha, Opus)
  without addons. MP4 needs standard+x264 on Linux; bundled native H.264 is
  the default on macOS/Windows when available. Explicitly name
  `ffmpeg-x264/libx264` to select the download. Removing x264 keeps H.264
  decoding. Only `ffmpeg/libx264` moved, to `ffmpeg-x264/libx264` (no alias);
  `ffmpeg/opus` and `ffmpeg/vp9` keep their IDs.
  A source build makes both with
  `node scripts/plugins/build.mts plugins/ffmpeg plugins/ffmpeg-x264`.
  Run `node scripts/plugins/build.mts --help` for build options and FFmpeg
  prefix examples.
  The macOS app also bundles `avfoundation`, and the Windows app
  `mediafoundation`; both use system libraries under MIT/Apache-2.0.
  Include `plugins/avfoundation plugins/mediafoundation` in source builds;
  each is skipped on other systems.
  Before building, make two separate native prefixes with
  `FFMPEG_VARIANT=standard|x264 scripts/build-ffmpeg-linux.sh <prefix>`:
  `PKG_CONFIG_PATH` selects standard (LGPL, libopus/libvpx) and
  `FFMPEG_X264_PKG_CONFIG_PATH` the x264 build (GPL). Windows uses
  `VCPKG_ROOT` (`ffmpeg[zlib,opus,vpx]`) and `FFMPEG_X264_VCPKG_ROOT`
  (`ffmpeg[x264]`, optional `FFMPEG_X264_VCPKGRS_TRIPLET`) instead.
  After building, set `CELESTA_PLUGIN_PATH` at the absolute path of
  `plugins/dist` (`export CELESTA_PLUGIN_PATH="$PWD/plugins/dist"` at the
  repository root).
  Run tests per package:
  `node scripts/plugins/run-cargo.mts plugins nextest -p celesta-codec-ffmpeg -p celesta-codec-ffmpeg-x264`
  (cargo-nextest; `test` instead runs `cargo test`).
  Run `node scripts/plugins/run-cargo.mts --help` for usage.
  Local builds may link a system GPL FFmpeg 8.1.x, but every native build
  opens each encoder (`--check-build`), so the standard FFmpeg needs libvpx
  and libopus. `--distribution` also validates licenses (`--check-license`):
  standard requires LGPL-only libraries. It refuses cross-compiles it cannot
  validate on the host.
  The root `LICENSE-MIT`/`LICENSE-APACHE` cover Celesta's source. FFmpeg
  license texts live at `plugins/ffmpeg/LICENSE-LGPL-2.1` and
  `plugins/ffmpeg-x264/LICENSE-GPL-2.0`; packages keep them and the source
  notices in each plugin's `licenses/`, not the package-wide license folder.
  `cargo install` uses every program named `celesta-codec-<name>` beside
  Celesta's executables, in name order (such as `celesta-codec-ffmpeg` and
  `celesta-codec-ffmpeg-x264`; each answers `--manifest`), when no plugin
  folder other than a project's has a plugin with the id it prints; that lookup is skipped in a Cargo build folder such as
  `target/release`. One that fails `--manifest` is left out, and the
  components of the plugin `<name>` then read as
  `skipped at discovery (<program>): <reason>` rather than `not installed`.
  Each of these FFmpeg programs also takes `--help` (`-h`), which says it is
  a plugin Celesta starts as a subprocess and points to `celesta doctor` and
  `celesta export --list-components --check`, or `--version` (`-V`); both
  exit 0 without checking FFmpeg's components. Any other argument prints the
  usage and exits 2.
- A plugin with the older `"roles": ["codec"]` is ignored: rebuild
  `plugins/ffmpeg`, or have the user install a release for their Celesta.
- They are not imported and have no content components. Every media plugin that
  may run is used: a file goes to the decoders listing its extension (all
  decoders when none does), the user's plugins first (`--plugin-dir`,
  `CELESTA_PLUGIN_PATH`, the user plugin folder, added folders), then
  bundled ones, then a project's own; within each, a higher `priority`
  first (so `ffmpeg` first among bundled ones), then search order. A decoder that does not read the
  file, fails, or does not start passes it to the next; one that misses
  its deadline, or is stopped by a cancelled export, ends the search with
  that error. The first that reads it keeps it. An export takes its muxer from the output's
  extension (bundled plugins first, then the user's, each by `priority`)
  and its encoders from the muxer's default codecs (the muxer's plugin
  first, then bundled, then the user's, each by `priority`); a project's components only when named. `--list-components`
  and `--describe` show them ([export.md](export.md#encoders-and-settings)).
- Between plugins with the same id, the earlier in search order wins, with
  one exception: a project's plugin cannot replace a media plugin bundled
  with Celesta (or the `cargo install` sibling), although project folders
  are searched first. It is skipped and reported, and the bundled one is
  used. Rename a project's media plugin rather than reusing `ffmpeg`.
- In the app, a project plugin that decodes files shows as an information
  entry in Problems (`<plugin> decodes <n> files in this project`) and on
  its Plugins tab row; it is not an error.
- Without a decoder, the app shows **No media decoder can run** in
  Problems and video and audio layers fail to decode. With no media plugin
  at all, a video export fails with `unsupported_output` (no muxer writes
  its extension; the hint says how to install the plugin), and a still
  export with `no_decoder`; a file no decoder reads fails with
  `unsupported_media` (see [export.md](export.md)).
- Video frames, decoded or sent to an export's video encoder (up to three
  ahead, so rendering and encoding overlap; fewer for very large frames
  such as 8K, keeping the frames in flight within 256 MiB), cross memory
  shared with the plugin's process when the plugin and its video encoder
  accept it (the `ffmpeg` plugin's do); otherwise, and for frames too large
  (decoded over 4096×2560; exported over about 33 megapixels, such as
  8192×4320, as the memory holds a frame in the largest format the encoder
  accepts, 16-bit RGBA for FFmpeg's, within 256 MiB), they go through its
  pipe. When Celesta cannot create the shared memory or hand it to the
  process, the frames go through the pipe and it prints
  `celesta: frames go through the pipe: <reason>` once on stderr.
  `CELESTA_CODEC_SHARED_MEMORY=0` keeps every frame, decoded or exported, in
  the pipe, for a media plugin that misbehaves with it.

- To A/B the same export, set `CELESTA_DECODE_YUV=0` before starting Celesta:
  decoded-frame offers are RGBA8 only, even on GPU paths that accept YUV.
  Unset or any other value preserves the usual format negotiation. Encoding
  and the plugin's RGBA conversion are unchanged.

- GPU export: opaque `ffmpeg/vp9` accepts YUV420P readback on supported
  hardware GPUs, skipping plugin swscale. Software renderers use RGBA16.
  VP9's default **Keep alpha** and ProRes retain RGBA16. To A/B, set
  `CELESTA_EXPORT_YUV=0` before starting Celesta: every encoder gets only
  RGBA offers (VP9: RGBA16; x264: RGBA8, or RGBA16 for 10-bit). Unset or
  other values keep normal negotiation. Decoding is unaffected.

- Decoded YUV: `ffmpeg` can answer NV12/I420; macOS `avfoundation` and
  Windows `mediafoundation` can answer
  offered NV12 for even-sized upright 8-bit 4:2:0 H.264/HEVC Main SDR with
  BT.601/709 matrix, compatible 601/709 primaries/transfer (or untagged),
  and left chroma siting. P3, linear and other transfers use RGBA.
  Alpha, rotation/mirroring, HDR, 10-bit,
  unsupported metadata and RGBA-only offers keep its existing RGBA path.
  Media Foundation disables video processing for NV12, validates negotiated
  matrix/range, and crops aligned decoder surfaces to the display aperture.

## The VRM plugin

The `vrm` plugin draws VRM 1.0 avatars (`.vrm`) as a 3D layer,
MToon-shaded as UniVRM draws them. It is in the registry (`celesta plugin
add vrm`, with Celesta's version on a pre-release; the desktop app reads the
`celesta.lock` of a trusted project and runs the locked versions, offering
to download them on opening a project whose locked plugins are missing). From a checkout of the Celesta repository, build `plugins/vrm` with
`node scripts/plugins/build.mts plugins/vrm` (after `pnpm install && pnpm
run build:runtime` at the repository root); it writes `plugins/dist/vrm`,
which the user copies into a plugin folder, or name `plugins/dist` with
`--plugin-dir`. To export video from a source checkout, build the media
plugin with it (`node scripts/plugins/build.mts plugins/vrm plugins/ffmpeg`),
so `--plugin-dir plugins/dist` names both.

If generating tangents for an MToon normal map exceeds the loading limits,
the avatar still opens with default tangents on the affected mesh primitive.
The load warning names that primitive; its normal-map shading may differ.

```tsx
import { Vrm } from '@celesta-plugin/vrm';

<Vrm src="./avatar.vrm" camera="bust" lookAt="camera" expressions={{ happy: 0.4 }} mouth="a" />
```

- `width`, `height`, `aspect`: the layer's size in pixels (both, or one
  and `aspect`, default 16:9; `aspect` alone keeps 1920 wide; none is
  1920×1080). Each side, given or computed, is 1 to 16384, or `<Vrm>`
  throws. It is drawn at that resolution, not scaled.
- `expressions`: weights 0..1 by VRM preset (`happy`, `aa`, `blink`, …) or
  the model's custom names; they win over `blink` and the mouth. `mouth`:
  `'a'`…`'o'`, `'closed'`, or vowel weights (`aa ih ou ee oh`).
  `lipSync` (a `LipSyncTrack`) with `mouthSmoothing` (frames, default 2)
  when `mouth` is absent. Either sets all five vowels (the rest 0), so a
  motion's vowels never leak through a closed or silent mouth; with
  neither, a motion's vowels play. `blink`: automatic blink timing. Set
  `false` to disable automatic blinks without overriding a clip's blinks.
- `lookAt`: `'camera'`, `[x, y, z]` in the avatar's space (metres, +Y up,
  facing +Z, its left at +X), or `{ yaw, pitch }` in degrees (yaw
  positive to the avatar's right, pitch positive up).
- `camera`: `'full'` (default), `'bust'`, `'face'`, or
  `{ position, target, fov?, near?, far? }`. Presets frame the avatar at
  rest on the layer's shape; `full` also fits a prop held out sideways,
  which moves the avatar off centre.
- `lights`: `{ directional: [{ direction, color, intensity }], ambient }`,
  at most 4 (a fifth throws), colours `#rgb`/`#rrggbb`; without
  `ambient`, the ambient is black. Default, the plugin's reference light
  (Unity's default light and ambient). `intensity`, and colour times
  `intensity`, must stay finite in f32, or the frame fails naming
  `lights.directional[i].intensity`.
- On open it reports the model's terms of use as notices; a term that
  likely forbids the video (author only, separately licensed people only,
  no commercial use, credit required) is a `warning`, and a term the file
  omits counts as VRM 1.0's strict default. It still draws: relay the
  terms, the user decides. Plain glTF PBR materials draw as flat base
  colour, with a note.
- First-person-only meshes are hidden (UniVRM's third-person view); a node
  annotated twice keeps its first annotation, as UniVRM, and each later
  one warns. Unknown humanoid bone and expression preset names in avatars
  are ignored with warnings; required humanoid bones must still be present.
  Repeated warnings of one kind list 20, then `and N more …`.
- Emission: `KHR_materials_emissive_strength`, else
  `VRMC_materials_hdr_emissiveMultiplier` (as UniVRM); a multiplier that is
  not a finite number refuses the model.
- Files: over 1 GiB, or glTF JSON over 64 MiB, refused. `src` may be a
  `.gltf` with `data:` URI buffers, but those are JSON too, so the whole
  `.gltf` is capped at 64 MiB. Buffers or images in other files: refused.
  Avatars and animation clips can declare supported VRM extensions in
  `extensionsRequired`; unsupported required extensions still refuse the file.
- Textures are written as image files to a cache: `celesta-plugin-vrm` in
  the user's cache folder, or `CELESTA_VRM_TEXTURE_CACHE`, which must be
  an absolute path to a real folder of the user's own, not writable by
  others. Each open removes the images unused for 30 days, then the least
  recently used past 2 GiB, and temporary files a crashed write left;
  images used within a day stay, and files the plugin did not write are
  never touched.
- Not yet: VRM 0.x (refused, with how to convert it to 1.0).

### Motion, constraints, and spring bones

```tsx
<Vrm src="./avatar.vrm" motion="./wave.vrma" />
```

```tsx
<Vrm
  src="./avatar.vrm"
  motions={[
    { src: './walk.vrma', loop: true },
    { src: './idle.vrma', from: 90, loop: true, fadeIn: 15 },
  ]}
  // Look over the avatar's left shoulder and back.
  tracks={{
    head: {
      yaw: [
        { frame: 120, value: 0 },
        { frame: 135, value: -40, easing: 'ease-in-out' },
        { frame: 165, value: -40 },
        { frame: 180, value: 0, easing: 'ease-in-out' },
      ],
    },
  }}
/>
```

- `motion`: one `.vrma` asset, played once from local frame 0. It is
  shorthand for `motions={[{ src: './wave.vrma' }]}` and holds the ending
  pose. Giving both props throws. Set `blink={false}` to let a clip's blink
  track play instead of the automatic blink.
- `motions`: `[{ src, from?, loop?, fadeIn? }]`, `src` a `.vrma`
  (`VRMC_vrm_animation` 1.0); `from` and `fadeIn` in frames of the
  enclosing sequence (default 0). Retargeted as UniVRM does: each bone's
  turn from rest, and the hips' travel scaled by the avatar's hips height
  over the clip's. Motions run in `from` order, each until the next
  starts; before the first the avatar rests; `loop` repeats, otherwise the
  last pose holds; `fadeIn` blends from the motion before. A clip's
  expression weights apply, but `expressions` wins key by key, and
  `mouth` or `lipSync` sets every vowel over the clip's. A
  non-finite `from`, or a negative or non-finite `fadeIn`, throws.
- `tracks`: `{ bone: { pitch?, yaw?, roll?, x?, y?, z? } }`, each a list
  of `{ frame, value, easing? }` (a fractional frame is rounded to the
  nearest), on top of the motions in the bone's frame from rest: degrees,
  turning as `lookAt`'s angles do: `yaw` to the avatar's right, `pitch`
  up, `roll` top to the avatar's right (negative `yaw` turns left,
  negative `pitch` nods down). `x`, `y`, `z`: metres, `hips` only (moves the avatar).
  An unknown bone or axis, `x`/`y`/`z` off the hips, an empty axis, or a
  non-finite frame or value throws. Eye tracks are rejected if the
  avatar's lookAt turns the eye bones, even when the `lookAt` prop is
  omitted. Expression-based lookAt does not block eye tracks.
- Node constraints follow every frame, in UniVRM's order. Spring bones
  (hair, skirts) step on a fixed 60 Hz clock from the layer's start, so
  any frame is the same however it is reached: scrubbed, played, or
  exported at 30 or 60 fps.
- Keep `motion`, `motions` and `tracks` constant across a layer's frames. The
  plugin keeps the springs' progress per set of them; data computed from
  the frame makes every frame step the springs from 0 s again. Per-frame
  values go in `expressions`, `mouth`, `lookAt` (the springs read none).
- Limits: 256 distinct clips a layer, 1 GiB of clip files and 1 GiB of
  their keys together; springs step up to 4 h into a layer (a later frame
  fails); an avatar whose springs are costly to step (about ten thousand
  nodes, or a few thousand spring–collider checks) reaches less, warns
  when it opens, and fails past its reach, naming the time.
- Not read: `VRMC_springBone_limit` (warned; those joints swing past their
  limits), a clip's `lookAt` animation, glTF animations after a clip's
  first. Springs ignore `lookAt` and expressions. No foot IK: as in
  UniVRM, a clip's rest hips offset or the avatar's leg proportions can
  leave the feet a few cm into or above the floor.
- Clips: `test.vrma` from pixiv/three-vrm (MIT); VRoid Project's free VRMA
  motion pack on BOOTH (pixiv): commercial use allowed, the files may not
  be redistributed, and the credit
  「キャラクターアニメーション: ピクシブ株式会社 VRoidプロジェクト」 (in
  English, "Animation credits to pixiv Inc.'s VRoid Project") is required
  where the video is published. Relay each clip's terms to the user.

## Errors

| Message | Fix |
| --- | --- |
| `the project declares registry plugins but has no celesta.lock; run \`celesta plugin install\`` (`plugins_unsatisfied`) | The project has `plugins.dependencies` but no lock. Run `celesta plugin install`, which writes and installs it; the user commits `celesta.lock`. |
| `celesta.lock does not match celesta.config.json for <ids>; run \`celesta plugin install\`` (`plugins_unsatisfied`) | A requirement changed, a dependency is not locked yet, or the lock names a plugin the config no longer has. Run `celesta plugin install` (not `--locked`, which fails the same way). |
| `the project's locked plugins are not installed: <id> <version> (<reason>); …; run \`celesta plugin install\`` (`plugins_unsatisfied`) | The locked version is not downloaded here (`it is not installed`), its files changed (`its installed files differ from the lock`), it is under a security advisory (`it is blocked by advisory <advisory>`), its folder cannot be read (the read error), or it does not load with this Celesta (`it does not load with Celesta <version>`). Run `celesta plugin install`; for a blocked version, `celesta plugin update <id>` with the user's agreement; for the last, `celesta plugin update`. |
| `the project's locked plugins are not installed: <id> <version> (there is no plugin in <folder>); …` or `(<folder> holds version <other>; …)` (`plugins_unsatisfied`) | The lock takes the plugin from a project folder (`local`), and that folder is not built or holds another version. Build the plugin into the folder (the project's own build script, if it has one); for another version, run `celesta plugin install` to lock it, with the user's agreement. |
| `<id> is not in the registry, and plugins/<id> holds version <v>, which <req> does not allow` or `…, and no plugin folder of the project (plugins.paths) holds it` | From `celesta plugin install`/`update`: neither the registry nor a project folder satisfies the dependency. Build the project's plugin, or fix the requirement or `plugins.paths`, as the user wants. |
| `celesta.lock was resolved with Celesta <old>, and this is Celesta <new>; <ids> cannot load with it. Run \`celesta plugin update\` to resolve them again` (`plugins_unsatisfied`) | The lock comes from another Celesta minor version. With the user's agreement, run `celesta plugin update`, which rewrites the lock for this Celesta, and have them commit it. |
| `<path>/celesta.config.json: plugins.dependencies entry "<id>": …`, `could not read <path>/celesta.config.json: …`, or `<path> is not a project settings file: …` (`plugins_unsatisfied`) | The project's `celesta.config.json` is not valid JSON, or a requirement or target in `plugins` is not valid. Fix what the message names. |
| `the project's celesta.lock could not be read: …` (`plugins_unsatisfied`) | The lock is not valid JSON, or a newer Celesta wrote it (`… was written in lock format <n>, which this Celesta <version> does not read; update Celesta`). Do not edit or delete it: tell the user to restore it from version control, or to update Celesta when the message says so. |
| `skipped a plugin: the project locks <id> <version>, which has no build for <host>; another copy of <id> is used if one is installed` | A warning, not an error: the locked version has no build for this computer (often a media plugin pinned for another OS). Another copy of the id runs if one is installed (a global one, `--plugin-dir`); if none is, an entry importing it fails as for any missing plugin. |
| `skipped a plugin: the project locks <id> <version>, which is turned off in your settings; another copy of <id> is used if one is installed` | A warning, not an error: the user turned the locked version off in the app's Plugins tab, so it gives way to the next copy of the id, as any turned-off plugin does. To use the locked version, the user turns it back on; do not change their settings for them. |
| `could not fetch <url>: …` | From `celesta plugin …`: the registry could not be reached (offline, or the network refused it). Tell the user; nothing in the project fixes it. Commands that work from what is already downloaded still run. |
| `/<file>.json: signature error: …` | From `celesta plugin …`: a registry file did not verify against the key built into Celesta. Do not retry with another registry or key; tell the user. |
| `no plugin "<id>" is installed: celesta.config.json declares it, but the project has no celesta.lock; …`, or `… but celesta.lock does not lock it yet; …` | The project declares the plugin, but it is not locked. Run `celesta plugin install` in the project folder (in the app, the user can choose Update Plugins… in the Plugins tab); the user commits `celesta.lock`. |
| `no plugin "<id>" is installed: celesta.lock names it, but no copy that can run is on this computer; …` | The locked version is not downloaded, or cannot run here. In the app, the user trusts the project and chooses Download; Problems says why when a copy cannot run (blocked, turned off, no build for this computer). Otherwise run `celesta plugin install`. |
| `no plugin "<id>" is installed: celesta.lock takes it from the project folder <folder>, but no plugin there can run; …` | The lock takes the plugin from a project folder that is not built (or whose plugin cannot run: Problems says why). Build it there; in the app, the user trusts the project and allows it in the Plugins tab. |
| `no plugin "<id>" is installed: celesta.config.json declares it, but the project's celesta.lock could not be read; …` | Do not edit or delete the lock: tell the user to restore it from version control. |
| `no plugin "<id>" is installed (looked in CELESTA_PLUGIN_PATH)` | In the app, the plugin may be waiting for the user's approval (Problems says so): ask the user to allow it, and do not work around the question. Otherwise the entry imports a plugin no folder provides: put it in the user plugin folder, pass `--plugin-dir`, or set `CELESTA_PLUGIN_PATH` (absolute paths). |
| `plugin "<id>" waits for your approval in the Celesta app, and does not run until you allow it (<folder>): …` | `Celesta-export` or MCP found the plugin, but the user has not allowed it in the app, or it changed since. Ask the user to allow it in the app's Plugins tab. Only when the user asks you to run it without approval: with `Celesta-export`, pass `--allow-plugin <id>` or `--plugin-dir <folder>`; for MCP, which takes neither, the user puts the folder in the server's `CELESTA_PLUGIN_PATH`. |
| `--allow-plugin <id> names no plugin that can run: …` | No usable plugin has that id. Read the skipped-plugin lines printed before it (an incompatible `celesta` range, a bad manifest, a folder others can write): a plugin skipped there must be fixed or replaced. If none names the id, check it against the plugin's manifest. |
| `…; <folder> was skipped: <reason>` | That folder's manifest has a bad id or names a file outside the folder (`..`, an absolute path, a link out). The plugin must be fixed; do not work around it. |
| `<folder>/celesta-plugin.json was skipped: the plugin <id> works with Celesta <range>, and this is Celesta <version>` | The plugin was made for other Celesta versions. Have the user install a release of it made for their Celesta; do not edit its manifest's `celesta` range. A later plugin with the same id, such as another release of a media plugin, is used in its place. |
| `<folder>/celesta-plugin.json was skipped: it does not say which Celesta versions it works with: …`, or `… its "celesta" range "<range>" is not a version range: …` | The manifest has no `celesta` range (a plugin built before ranges were required) or one that is not a Cargo version range. Rebuild it with Celesta's `scripts/plugins/build.mts`, which writes the range, or get a newer release. |
| `<folder>/celesta-plugin.json was skipped: it speaks plugin protocol <n>, and this Celesta speaks protocol <m> with content plugins` (or `media plugins`) | The plugin speaks another version of the plugin protocol than this Celesta does for its role (content plugins 1, media plugins 2). Have the user install a release of it made for their Celesta; do not edit its manifest's `protocol`. |
| `<folder>/celesta-plugin.json was skipped: a project plugin cannot replace Celesta's bundled media plugin <id>` | A project's own plugin uses the id of a media plugin that comes with Celesta, which it may not replace. Give the project's plugin another id. |
| `<folder>/celesta-plugin.json: a media component was skipped: media.decoders[<i>]…` | That decoder's entry is malformed, has a bad `id`, or repeats another decoder's `id`; the plugin's other decoders still work. The plugin must be fixed. |
| `plugin "<id>" has no JavaScript module` | The plugin has only a program; its layers come from another package. |
| `… has no executable for this platform` | The plugin was not built for this OS and CPU. |
| `plugin "<id>": …` | The plugin's own error, such as a missing asset. |
| `plugin "<id>": texture <n>'s path "<path>" is relative; a plugin gives texture files as absolute paths` | The plugin's program sent a texture file by a path relative to its own folder, which Celesta would look up from its own. The plugin must be fixed. |
| `plugin layer <layer> cannot be drawn: …` | The plugin answered with meshes or a scene that fails Celesta's checks (bad indices, counts that do not match, a camera that sees nothing, more than 4 directional lights, a material shader that does not compile, parameters of the wrong size, a material that needs tangents on geometry without them, a model's or frame's canvas with a side under 1 or over 16384, a texture with a side of 0 or over the GPU's limit, `texture 0 is 9000x100, outside 1 to 8192 texels a side`, vertex data or a morph target offset that is NaN or infinite, `geometry 0's normals are not finite at vertex 12`; mesh groups out of order or nested more than 8 deep, a mask threshold outside 0 to 1, `frame lists mesh 3 twice`, `group 0's drawn meshes are not drawn together`, `masks by groups are not drawn yet`). The plugin must be fixed. |
| `the texture cache <path> is not an absolute path; set CELESTA_VRM_TEXTURE_CACHE …` (or `is a symbolic link`, `belongs to another user`, …) | The VRM plugin's texture cache is unsafe or relative: have the user set `CELESTA_VRM_TEXTURE_CACHE` to an absolute path of a folder of their own. |
| `the file is larger than the 1024 MiB the VRM plugin reads`, `the glTF JSON is <n> bytes, more than the 64 MiB the VRM plugin reads` | The model is past the VRM plugin's limits (a `.gltf`'s `data:` buffers count as JSON). Use a smaller file, or a `.vrm` instead of a `.gltf`. |
| `lights.directional[<i>].intensity is not finite: …`, or `… intensity times its color is not finite: …` | A `<Vrm>` light's `intensity` is too large for f32: lower it. |
| `<id> (layer <layer>): …`, or `note: <id> (layer <layer>): …` for information | Not an error: the plugin's notice about a model it opened, such as its terms of use. The exporter's terminal output prints a warning as a `warning: …` line. The app's Problems tab lists the previewed frame's notices as the message itself. After an export, it logs one entry with the export's lines as the terminal prints them. `--json` lists either kind among `warnings` as the message itself, a note keeping its `note: `. Relay it to the user; do not try to silence it. |

## Writing one

Every manifest gives `celesta`, the Celesta versions the plugin works with
as a Cargo version range (`">=0.10.0, <0.11.0"`); a plugin without one, or
whose range leaves out the running Celesta, is skipped, as is one whose
`protocol` is not `1`. The range covers what the program relies on beyond
`protocol` (the message format alone, still `1`)
and the `react`/`@celesta.studio/*` APIs the module uses. A pre-release
Celesta (`0.10.0-beta.1`) matches only a range naming a pre-release of
that version. `scripts/plugins/build.mts` writes the range from the Celesta
it builds against. A repository plugin's `plugin.json` may list `os`
(`["macos"]`, `["windows"]`): `build.mts` then builds it on those systems
only and skips it elsewhere.

A manifest may give `license`, an SPDX license expression for the plugin
as distributed (`"MIT OR Apache-2.0"`, `"(MIT OR Apache-2.0) AND
LGPL-2.1-or-later"`). A license outside the SPDX list is a `LicenseRef-…`
identifier in the expression with an entry in `licenseRefs`
(`{ "LicenseRef-Acme": { "name": "Acme License", "url": "https://…" } }`,
`url` optional). Celesta does not read them; the registry checks them at
publish (capital `AND`/`OR`/`WITH`, single spaces, current SPDX identifiers
in the list's spelling) and its site and `celesta plugin info` show them.
`plugin.json` takes the same keys and `build.mts` copies them (its
`licenses` key is the license files to copy, a separate thing).

A component that draws a layer for the plugin's program renders
`<PluginLayer plugin="<id>" assets={{ name: src }} data={json} />` from
`@celesta.studio/react` (`time` defaults to the enclosing sequence's; the
other props place the layer). Never import `@celesta.studio/react/internal`
in a plugin module: it is not stable.

The manifest's optional `components` puts a component in the app's Add
menu: `{ "name": "Flag", "label": "Flag", "src": "image", "props": {
"amplitude": 0.06 } }`. `name` is the export (a capitalized identifier).
With `src` (`image` or `video`) it is added like an Image (`src`, `x`, `y`,
`width`); without, like a Rect's box (`x`, `y`, `width`, `height`). `props`
(strings, numbers, booleans) follow those and may not repeat them.
`"src": "model"` is a file the plugin reads itself: it needs `extensions`
(lowercase letters and digits, no dot, no repeats, e.g. `["glb"]`) and
`aspect` (width / height, 1/16384 to 16384) for the drawn box. It is
added like an Image, `width` only, so the component's own default aspect
must equal `aspect`.

A plugin's program answers each frame with either 2D meshes or a 3D scene
(skinned, morphing geometry with materials and a camera; Celesta draws it
with depth; each material is Celesta's unlit one or the plugin's own in
WGSL, which can shade with the directional lights (at most 4) and
spherical-harmonics ambient light the program sends and add an outline; a
frame can replace a material's parameters, and set the layer's canvas for
that frame in place of the model's, each side 1 to 16384, as a resolution
the component passes in `data`), and may return notices when it opens a
model. Meshes can blend with what is below in twenty color blends (layer
blend modes plus `addGlow`, `linearBurn`, `linearLight`) drawn `over`,
`atop`, `out`, `conjoint`, or `disjoint`; sit in offscreen groups (at most
8 deep) composited as one with their own opacity, colors, mask, and blend;
read textures as clear outside [0, 1] (`outside: "clear"`); and be masked
by ordered sources that mask or dodge, each with an optional alpha
threshold. A plugin using these declares a `celesta` range starting at the
release that added them; an older Celesta draws it wrong silently. A frame must depend only on the model, time, and `data`: Celesta
may ask for the same frame again. A material's WGSL may not bind resources or declare entry
points, `var<workgroup>` variables, `override` constants, names WGSL
predeclares (such as `clamp` or `vec4f`), or names starting with `celesta`
in any letter case.

A plugin in a repository of its own depends on the `celesta-plugin` crate
from crates.io (`celesta-plugin = "0.10"`; `celesta-plugin-host` and
`celesta-gpu-renderer` for tests that run its program). Its module needs a
checkout of the Celesta repository, as `@celesta.studio/*` is not on npm:
build with the checkout's `node scripts/plugins/build.mts <its folder>`,
which wants `plugin.json`'s `cargoPackage` to be the binary's name too, an
up-to-date `Cargo.lock`, and `@celesta.studio/*` imports (the older
`@celesta/*` names fail to resolve). `examples/plugins/README.md` has the
details.

Start from the samples in the Celesta repository's `examples/plugins`
(`flag`: a program that returns meshes; `turntable`: a program that returns
a 3D scene; `beep-voice`: a module-only speech channel),
`docs/handoff/2026-11-01-plugin-system.md` (manifest and protocol), the
later `docs/handoff/2026-11-02-plugin-*.md` notes (search locations,
approval, `components`), `docs/handoff/2026-11-03-plugin-scene-content.md`
(scenes, notices, the current `ContentProvider`), and
`docs/handoff/2026-11-03-plugin-scene-materials.md` (materials in WGSL and
their interface, lights, render queues, outlines, per-frame parameters),
and `docs/handoff/2026-11-03-plugin-vrm.md` (the VRM plugin, its own
material, and model-file components). A plugin with a bad component is
skipped whole, like one with a bad id.
