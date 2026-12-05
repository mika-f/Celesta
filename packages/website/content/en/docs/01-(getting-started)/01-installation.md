Download the Celesta package for your operating system from the release assets. Check the release notes for the supported OS versions and available architectures.

- [Download for macOS ↓](celesta:download/macos)
- [Download for Windows ↓](celesta:download/windows)

Looking for another version or architecture? [Browse all releases](celesta:download/all).

> [!NOTE]
> **Everything you need to run Celesta**
> The macOS and Windows packages include the React runtime, Node.js, and the FFmpeg media plugin that reads and writes video and audio. You do not need to install Rust, Node.js, pnpm, or FFmpeg separately to create and export videos.

Of the FFmpeg builds, the app includes only **standard `ffmpeg`**, for media
decoding, ProRes/MOV, and WebM (VP9 and Opus). macOS also bundles AVFoundation
and Windows Media Foundation; their H.264 encoders provide MP4 when available.
Linux H.264/MP4 needs the separate **ffmpeg-x264** download. See
[Optional codec downloads](/en/docs/plugins/#optional-codec-downloads).

## 1. Install the app

::::tabs[Installation platform]{default="macOS"}
:::tab[macOS]

1. Download the `macos-arm64.dmg` package (Apple Silicon). The full filename includes the release version. Release builds do not include an Intel Mac (`x64`) DMG; on an Intel Mac, see [Build from source](/en/docs/build-from-source/).
2. Open the disk image and drag **Celesta** into **Applications**.
3. Eject the disk image, then open Celesta from Applications.

:::
:::tab[Windows]

Download the `windows-x64-setup.exe` installer, run it, and open Celesta from the Start menu. The full filename includes the release version.

Prefer a portable app? Download the `windows-x64.zip` package, extract the entire archive, and launch `Celesta.exe`. Keep the runtime directory and DLLs beside the executable.

:::
:::tab[Linux]

For headless Linux on x86_64 (Ubuntu 22.04 or newer, glibc 2.35+), download
`Celesta-<version>-linux-x64.tar.gz` from the release assets. It contains the
unified CLI, the standalone exporter, Node.js, the React runtime, and the
standard FFmpeg plugin, but no desktop editor.

On Ubuntu, install the system libraries, a software Vulkan driver, and a
font (hardware Vulkan also works if your system already has a driver):

```sh
sudo apt-get install ca-certificates libatomic1 zlib1g libvulkan1 mesa-vulkan-drivers fonts-dejavu-core
tar -xzf Celesta-<version>-linux-x64.tar.gz
./Celesta-<version>-linux-x64/bin/celesta doctor
```

Replace `<version>` with the release version. Move the entire extracted
directory together; if you want `celesta` on PATH, add its `bin` directory.
See [Create a project](/en/docs/create-project/) to start from the CLI, or
[Build from source](/en/docs/build-from-source/) for the Linux desktop editor.

:::
::::

## 2. Create your project

Choose **File → Create New Project…**, or the toolbar’s **Create New Project…** button, and select a folder such as `Documents/my-video`. The folder picker can create a new folder. Celesta initializes it and opens `film.tsx`. Keep projects separate from the installed app. See [Create a project](/en/docs/create-project/) for the CLI equivalent and generated files.

## 3. Edit your first scene

Open `film.tsx` in your text editor, change the title or colors, and save. Celesta reloads the preview. Press `Space` to play. For animation, save the [React title example](/en/docs/react-compositions/) as `first-scene.tsx`, then choose **File → Open…** and select it.

The app includes React examples such as `title.tsx`. See [where to find them](/en/docs/examples/).

## Updating Celesta

To see which version you have, choose **Celesta → About Celesta**. The window also shows your operating system, GPU, and Node.js version. Click the version to copy all of it, for example into a bug report.

Quit Celesta and install the newer release package. For portable Windows builds, extract the new version into its own folder and launch it from there. Keep your projects and media in your Documents directory so they stay separate from app updates.

Working on Celesta itself? See [Build from source](/en/docs/build-from-source/) for the developer setup.
