# GPL corresponding-source offer

Celesta's own source code is licensed under MIT OR Apache-2.0 (see
`LICENSE-MIT` and `LICENSE-APACHE`, at the repository's root and beside this
file in a package) and is always available at <https://github.com/celesta-studio/Celesta>.

Celesta's own executables link no FFmpeg. The standard app packages include
only the LGPL `ffmpeg` plugin. The separately downloadable `ffmpeg-x264`
archive and the Linux image contain `celesta-codec-ffmpeg-x264`, a separate program
in its own plugin folder (`ffmpeg-x264`), that
links an FFmpeg build compiled with the `x264` encoder enabled. `x264` is
licensed under the GNU General Public License version 2 or later
(GPL-2.0-or-later), and FFmpeg itself is dual-licensed LGPL/GPL, becoming
GPL-licensed as a whole once a GPL-only component such as `x264` is enabled.
Under GPLv2 Section 3, the codec plugin's program, which links this build,
therefore may only be distributed as object/executable code together with
either the complete corresponding source or a written offer for it. This file
is that offer; a copy of it ships in the codec plugin's `licenses` folder.

The bundled `ffmpeg` plugin, which provides decoding, muxing, and every other
encoder (ProRes, VP9, AAC, Opus, PCM), is a separate LGPL program; it does not
link the GPL FFmpeg build.

## The offer

For any Celesta `ffmpeg-x264` plugin release you received in object/executable
form on Windows, macOS or Linux (including in the Linux Docker image), we will provide, for a charge no more than our cost of physically
performing source distribution, a complete machine-readable copy of the
corresponding source code for the GPL-licensed components in that specific
build (FFmpeg and `x264`, built with the same version and configuration used
for that release, and the codec plugin's own source, which is in this
repository under `plugins/ffmpeg-x264`), and the shared FFmpeg implementation under `plugins/ffmpeg`, on a medium customarily used for software
interchange.

This offer is valid for at least three years from the date you received the
release, for anyone who possesses that release in object/executable form.

To request source under this offer, open an issue at
<https://github.com/celesta-studio/Celesta/issues> naming the release version (from
the plugin ZIP filename or its `celesta-plugin.json`) and the
platform (Windows, macOS or Linux). For a Docker image, also include its tag
and digest if available, and the recorded native source-package version.

## Locating the exact build

Corresponding source includes the upstream releases and any build-system
patches (including the pinned vcpkg port and Debian/Ubuntu source-package patches), together with the plugin
and shared implementation. Upstream locations:

- FFmpeg: <https://ffmpeg.org/download.html> (or <https://github.com/FFmpeg/FFmpeg>)
- x264: <https://code.videolan.org/videolan/x264>

The exact versions and build configuration used for a given release are
recorded by the build scripts: `FFMPEG_VARIANT=x264` in
`scripts/build-ffmpeg-linux.sh` (Unix), and the vcpkg `ffmpeg[x264]` build
in `.github/workflows/ffmpeg-windows.yml`, published as the
`Celesta.FFmpeg.Windows.X264` package and pinned in
`.github/actions/setup-ffmpeg/action.yml` (Windows). That package carries
this offer beside vcpkg's tree. Each ZIP includes native
notices: vcpkg's share tree in `licenses/native` on Windows,
`licenses/homebrew.json` on macOS, and `licenses/native/debian-packages.json` on Linux.
The Linux image uses the same Ubuntu 22.04 x264 packager and preserves these
notices under `/opt/celesta/plugins/ffmpeg-x264/licenses`. The
Linux inventory records the binary package version and exact source-package
name/version, including the distribution revision. Its corresponding source
includes that distribution's patches, not only the upstream x264 tarball.
Use the recorded distribution and source-package version when requesting
materials. The x264 build does not link libvpx or libopus; those libraries
belong to the bundled LGPL `ffmpeg` plugin.

## Full license text

The complete GPL-2.0 text is stored at
`plugins/ffmpeg-x264/LICENSE-GPL-2.0` in the repository. In release packages,
it is copied alongside this offer into the x264 plugin's `licenses` folder.
These GPL terms concern the linked x264 plugin build; Celesta's own source
remains MIT OR Apache-2.0.
