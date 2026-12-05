Make a short dialogue video from the installed template. The first export is silent and uses the included portraits. You don't need to download media or install VOICEVOX, Node.js, or a package manager. The template loads its font from Google Fonts.

## Make your first MP4

1. **Install Celesta v0.11.0.** On a Mac with Apple silicon, download [the arm64 DMG](https://github.com/celesta-studio/Celesta/releases/download/v0.11.0/Celesta-0.11.0-macos-arm64.dmg), open it, and drag Celesta to Applications. On Windows x64, run [the x64 installer](https://github.com/celesta-studio/Celesta/releases/download/v0.11.0/Celesta-0.11.0-windows-x64-setup.exe). Then open Celesta. This release has no Intel Mac DMG.
2. **Create a project.** Choose **File → Create New Project…**, select **キャラクター会話** (Character dialogue, template ID `dialogue`), and choose a new folder. Celesta opens `film.tsx`. It reads the script from `script.json` in the same folder.
3. **Change one line.** Open `script.json` in your text editor. In the first entry of `lines`, replace the `text` value with your own line, leaving the surrounding quotes. For example, change `こんにちは、しずくです。` to `はじめての動画です！`. Save the file. For this first export you can leave `reading`, which controls the mouth shapes, unchanged.
4. **Check the subtitle.** Return to Celesta and press Space to play. The first line appears after about one second. If you still see the old line, choose **File → Reload** and play from the start again.
5. **Export and play the file.** Choose **File → Export…**. Set **Container** to **MP4 · FFmpeg** and **Range** to **Whole composition**. Click **Export…** at the bottom and save as `first-video.mp4`. When the export finishes, open the file and check that it shows your new subtitle. If MP4 isn't available, check the message under **Preset** and the [export guide](/en/docs/export/#from-the-app).

## Optional: give the same line a voice with VOICEVOX

1. Open [VOICEVOX](https://voicevox.hiroshiba.jp/) locally, paste your new subtitle as one line, and choose a voice. Use **ファイル → 音声書き出し** (File → Export audio), then save the resulting WAV as `assets/voices/001.wav` inside the Celesta project. Create the `voices` folder if needed.
2. Add `"voice": "assets/voices/001.wav"` to the first entry in `script.json`, and change its `reading` to match what is spoken (for the example above, `はじめてのどうがです`). Keep the other entries unchanged. Save, reload in Celesta, and play from the start. The first line now follows the WAV's duration; the other lines remain silent.
3. Export a new MP4 with an audio encoder selected under **Audio**, not **None**. Before sharing the file, check the selected voice's terms and required credits.

This WAV workflow does not need a Celesta plugin. To synthesize and cache lines from the script automatically, see the [VOICEVOX plugin guide](/en/docs/voicevox/#synthesize-a-script).
