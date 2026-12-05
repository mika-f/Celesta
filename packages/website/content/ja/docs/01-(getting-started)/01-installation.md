リリースアセット（配布ファイル）から、お使いの OS に対応する Celesta パッケージをダウンロードします。対応 OS のバージョンとアーキテクチャはリリースノートで確認してください。

- [macOS 用をダウンロード ↓](celesta:download/macos)
- [Windows 用をダウンロード ↓](celesta:download/windows)

ほかのバージョンやアーキテクチャをお探しの場合は、[すべてのリリース一覧](celesta:download/all)をご覧ください。

> [!NOTE]
> **Celesta の実行に必要なものを同梱**
> macOS と Windows のパッケージには React ランタイム、Node.js、動画と音声を読み書きする FFmpeg メディアプラグインが含まれています。動画の作成と書き出しのために Rust、Node.js、pnpm、FFmpeg を別途インストールする必要はありません。

FFmpeg のビルド構成のうち、アプリに同梱されるのは**標準の `ffmpeg`** のみです。メディアのデコード、ProRes/MOV、WebM（VP9 と Opus）の書き出しに対応します。さらに macOS 版には AVFoundation プラグイン、Windows 版には Media Foundation プラグインも同梱されており、H.264 エンコーダーが利用可能な環境では MP4 を書き出せます。Linux で H.264/MP4 を書き出すには、**ffmpeg-x264** を別途ダウンロードする必要があります。詳しくは[追加コーデックのダウンロード](/ja/docs/plugins/#追加コーデックのダウンロード)をご覧ください。

## 1. アプリをインストール

::::tabs[インストール先の OS]{default="macOS"}
:::tab[macOS]

1. Apple Silicon 向けの `macos-arm64.dmg` をダウンロードします。完全なファイル名にはリリースのバージョンが含まれます。リリース配布には Intel Mac（`x64`）向け DMG は含まれないため、Intel Mac の場合は[ソースからビルド](/ja/docs/build-from-source/)をご覧ください。
2. ディスクイメージを開き、**Celesta** を **Applications** にドラッグします。
3. ディスクイメージを取り出し、Applications から Celesta を開きます。

:::
:::tab[Windows]

`windows-x64-setup.exe` インストーラーをダウンロードして実行し、スタートメニューから Celesta を開きます。完全なファイル名にはリリースのバージョンが含まれます。

ポータブル版を使う場合は `windows-x64.zip` をダウンロードし、アーカイブ全体を展開して `Celesta.exe` を起動します。ランタイムのディレクトリと DLL は実行ファイルと同じフォルダに置いてください。

:::
:::tab[Linux]

x86_64 のヘッドレス Linux（Ubuntu 22.04 以降、glibc 2.35 以上）では、リリースアセット（配布ファイル）から `Celesta-<version>-linux-x64.tar.gz` をダウンロードします。統合 CLI、単体のエクスポーター、Node.js、React ランタイム、標準 FFmpeg プラグインが同梱されます。デスクトップエディターは含まれません。

Ubuntu では、システムライブラリ、ソフトウェア Vulkan ドライバ、フォントをインストールします（Vulkan 対応のハードウェアドライバがある場合はそれも使用できます）。

```sh
sudo apt-get install ca-certificates libatomic1 zlib1g libvulkan1 mesa-vulkan-drivers fonts-dejavu-core
tar -xzf Celesta-<version>-linux-x64.tar.gz
./Celesta-<version>-linux-x64/bin/celesta doctor
```

`<version>` はリリースのバージョンに置き換えてください。移動する場合は、展開したディレクトリ全体をまとめて移動してください。`celesta` を PATH から実行するには、その中の `bin` ディレクトリを PATH に追加します。CLI で始めるには[プロジェクトの作成](/ja/docs/create-project/)、Linux でデスクトップエディターを使うには[ソースからビルド](/ja/docs/build-from-source/)をご覧ください。

:::
::::

## 2. プロジェクトを作成

**File → Create New Project…** またはツールバーの **Create New Project…** ボタンを選び、`Documents/my-video` などのフォルダを指定します。フォルダ選択画面で新規フォルダを作成することもできます。Celesta がそのフォルダを初期化し、`film.tsx` を開きます。プロジェクトはインストールしたアプリとは別の場所に置いてください。CLI での操作と生成されるファイルについては、[プロジェクトの作成](/ja/docs/create-project/)をご覧ください。

## 3. 最初のシーンを編集

テキストエディタで `film.tsx` を開き、タイトルや色を変えて保存します。Celesta がプレビューを再読み込みします。`Space` で再生できます。アニメーションを試すには、[React のタイトルサンプル](/ja/docs/react-compositions/)を `first-scene.tsx` として保存し、**File → Open…** から選択します。

アプリには `title.tsx` などの React サンプルが含まれています。保存場所は[サンプルの案内](/ja/docs/examples/)を参照してください。

## Celesta の更新

現在使っているバージョンは、**Celesta → About Celesta** で確認できます。このウィンドウには OS、GPU、Node.js のバージョンも表示されます。バージョンをクリックするとこれらがまとめてコピーされるので、不具合の報告などに貼り付けられます。

Celesta を終了し、新しいリリースのパッケージをインストールします。Windows のポータブル版は、新しいバージョンを別のフォルダに展開して起動します。プロジェクトとメディアを Documents フォルダに置けば、アプリの更新から独立して保管できます。

Celesta 本体の開発については、[ソースからのビルド](/ja/docs/build-from-source/)をご覧ください。
