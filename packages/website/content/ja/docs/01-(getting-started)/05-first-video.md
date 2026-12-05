インストールした Celesta のテンプレートから、短い会話動画を作ります。最初は同梱の立ち絵で無音の動画を作るので、素材の追加や VOICEVOX、Node.js、パッケージマネージャーのインストールは不要です。テンプレートはフォントを Google Fonts から読み込みます。

## 最初の MP4 を作る

1. **Celesta v0.11.0 をインストールします。** Apple シリコン搭載 Mac では [arm64 版 DMG](https://github.com/celesta-studio/Celesta/releases/download/v0.11.0/Celesta-0.11.0-macos-arm64.dmg) を開き、Celesta を「アプリケーション」へドラッグします。Windows x64 では [x64 版インストーラー](https://github.com/celesta-studio/Celesta/releases/download/v0.11.0/Celesta-0.11.0-windows-x64-setup.exe) を実行します。インストール後に Celesta を開きます。このリリースには Intel Mac 用の DMG はありません。
2. **プロジェクトを作ります。** **File → Create New Project…** を選び、**キャラクター会話**（テンプレート ID は `dialogue`）を選択して、新しいフォルダーを指定します。Celesta が `film.tsx` を開きます。台本は同じフォルダーの `script.json` から読み込みます。
3. **台詞を一行変えます。** テキストエディターで `script.json` を開き、`lines` の最初の項目の `text` を自分の台詞に変えます。たとえば `こんにちは、しずくです。` を `はじめての動画です！` に変えます。前後の引用符は残したまま保存します。まずは口の動きに使う `reading` はそのままで構いません。
4. **字幕を確認します。** Celesta に戻り、Space キーで再生します。約1秒後に最初の台詞が表示されます。古い台詞のままなら、**File → Reload** を選んで最初から再生し直します。
5. **書き出して再生します。** **File → Export…** を選び、**Container** を **MP4 · FFmpeg**、**Range** を **Whole composition** にします。下部の **Export…** を押して `first-video.mp4` として保存します。書き出しが終わったらファイルを開き、自分の字幕が出ることを確認します。MP4 を選べない場合は、**Preset** の下に表示される案内と[書き出しガイド](/ja/docs/export/)を確認してください。

## 任意：同じ台詞に VOICEVOX の音声を付ける

1. ローカルで [VOICEVOX](https://voicevox.hiroshiba.jp/) を開き、変更した台詞を一行入力して話者を選びます。**ファイル → 音声書き出し**で生成した WAV を、Celesta のプロジェクト内に `assets/voices/001.wav` として保存します。`voices` フォルダーがなければ作ります。
2. `script.json` の最初の項目に `"voice": "assets/voices/001.wav"` を追加し、`reading` を実際の読み（上の例なら `はじめてのどうがです`）に変えます。他の項目はそのままにします。保存後、Celesta で再読み込みして最初から再生します。最初の台詞だけが音声の長さに合わせて再生され、他の台詞は無音のままです。
3. **Audio** で **None** ではなく音声エンコーダーを選び、別名で MP4 を書き出します。動画を公開する前に、使った音声の利用条件と必要なクレジットを確認してください。

WAV を追加するだけなら Celesta のプラグインは不要です。台本から直接音声を合成してキャッシュしたい場合は、[VOICEVOX プラグインのガイド](/ja/docs/voicevox/)を参照してください。
