## ブラウザから

[Web エディター](/ja/#playground)で TSX コンポジションを開くか編集し、**MP4 に書き出す**を選びます。ソース、プレビュー、書き出しは Celesta の React シーン評価器を使います。**メディアを追加**でローカルのメディアファイルを名前で追加できます。ブラウザには H.264 の WebCodecs 対応が必要で、音声を含める場合は AAC エンコードにも対応している必要があります。ブラウザのプレビューは無音ですが、書き出した MP4 には一定速度の音声クリップを含められます。文字の計測・自動調整（`TextBox`、`fitText`、`useFitText`、`measureText`、`useTextMetrics`）、PSD、プロジェクトのタイムライン、`prepare()`、外部インポート、音声のピッチ（`pitch` / `preservePitch`）、ネイティブ描画による出力には、インストールしたアプリまたは CLI を使ってください。

## アプリから

FFmpeg の構成のうち、アプリに同梱されているのは標準の `ffmpeg` のみです。
ProRes/MOV と WebM（VP9 と Opus）は追加ダウンロードなしで使えます。macOS 版には `avfoundation/h264`、Windows 版には
`mediafoundation/h264` も同梱されており、利用可能であればユーザーが追加した x264 より優先して
MP4 の既定の映像エンコーダーになります。Linux で H.264/MP4 を書き出すには **ffmpeg-x264** が必要です。
どの OS でも x264 を選ぶには `ffmpeg-x264/libx264` を明示してください。
詳しくは[追加コーデックのダウンロード](/ja/docs/plugins/#追加コーデックのダウンロード)を参照してください。

保存済みの書き出し設定がない場合、書き出しページは既定のエンコーダーがインストールされている
コンテナを選びます。H.264 がインストールされていれば MP4、標準版のみの場合は ProRes/MOV で開きます。
インストールされている H.264 エンコーダーがこのコンピューターで動作しない場合
（Media Feature Pack のない Windows N など）は、使用できる次のコンテナで開き、
MP4 を選ばなかった理由と使えるようにする方法が **Preset** の下に警告として表示されます。
明示したパス、プリセット、前回の書き出しの形式はそのまま保持され、代わりに該当のエラーが表示されます。

タイトルバーの **Export**、または **File → Export…**（`⌘ Shift E`、`Ctrl Shift E`）で書き出しページを開きます。ページは左側の **Assets** パネルと入れ替わり、ビューア、右のドック、タイムラインはそのまま残るため、コンポジションを確認しながら設定できます。ページを閉じるには、もう一度 **Export** を押すか、パネルの閉じるボタン（×）を押すか、Escape キーを押します。選択した内容は保持されます。上から順に次の項目があります。

- **Preset**：Celesta の既定の設定を使う **None** に続いて、プロジェクトのプリセットが **This project**、自分のプリセットが **My presets** の下に並びます（後述の「書き出しプリセット」）。
- **Container**：ファイルを書くマルチプレクサーです。H.264 の動画なら **MP4 · FFmpeg**、透過動画なら **QuickTime · FFmpeg** か **WebM · FFmpeg**（後述の「透過動画」）、アニメーション GIF なら **GIF · Built-in**（後述の「アニメーション GIF」）を選びます。
- **Range**：**Whole composition**（全体）か、タイムラインで In と Out（`I` と `O`）を使って指定した開始・終了です。**Clear** で全体に戻せます。
- **Video** セクション：映像エンコーダーとその設定です。エンコーダーの分け方どおりにまとまって並びます。ほかの選択のときだけ効く設定は、その選択をするまで隠れています。使うことの少ない設定は **Advanced** の中にあり、最初は閉じています。
- **Audio** セクション：音声エンコーダーとその設定です。音声のない動画にするには **None** を選びます。最後に **Loudness** があり、**Off**、**Streaming (-14 LUFS)**、**Broadcast (-23 LUFS)** のいずれかで、サウンドトラックをラウドネスの目標値に合わせます（後述の「配信・放送向けのラウドネス」）。選んだ値はアプリを終了するまで保たれます。音声エンコーダーが **None** のときや、コンテナが音声を受け付けないときは、書き出しに音声が入らないので、**Loudness** は無効になり、音声を書き出さない旨の注記が表示されます。

コンポーネントには **ProRes (prores_ks) · FFmpeg** のように名前とプラグインが表示され、プロジェクトに付属するプラグインのものには **(project)** が付きます。ページを開くと、Celesta は各メディアプラグインに、どのコンポーネントがこのコンピューターで使えるかを問い合わせます。応答が返るまでは **Checking…** と表示され、使えないものは一覧に残りますが選択できず、理由が添えられます。まったく応答できなかったプラグインには、次にページを開いたときに再度問い合わせます。ページは、プロジェクトに既定のプリセットがあればそれで、なければ前回書き出したときの選択で、それもなければ `.mp4` の既定の設定（使えなければ上記のとおり次に使えるコンテナ）で開きます。読み込めないプリセットファイルがあると、**Preset** の下にそのファイル名と問題点が表示され、そのプリセットは一覧に出ません。

**Container** を変えると、ページで選んだエンコーダーや、選んだプリセットが指定しているエンコーダーは、新しいコンテナが受け付ければ設定ごと残ります。それ以外のエンコーダーは新しいコンテナの既定に替わるので、**MP4** から **QuickTime** に変えると、`.mov` に書き出すときと同じく ProRes 4444 と PCM 音声になります。**None** にした音声はオフのままです。IVF のように音声を受け付けないコンテナのせいで外れただけの音声は、次に音声を受け付けるコンテナを選ぶと戻ります。

ページ下部の **Export…** を押すか、ページで Enter キーを押して、保存先を選びます。保存パネルにはコンテナの最初の拡張子が入っており、コンテナが書かない拡張子を付けた名前はその拡張子に置き換わります。保存先を決めるとエディターは編集の画面に戻り、進捗はステータスバーに表示されます。バーと、描画した割合とフレーム数、描画の速さ、描画の残り時間が `42%  252/600  31.5 fps  0:11 left` のように並びます。速さと残り時間は、描画が始まって 1 秒たつと表示されます。開始中、音声のミックス中、Mux 中は進み具合を測れないため、バーが動き続け、ステータスバーにその段階が表示されます。ページを閉じても選んだ内容は残り、アプリを終了するか、別のプロジェクトを開くか、JSON プロジェクトやプラグインを再読み込みするまで、次に開いたときもそのままです。保存パネルを開いている間は、プロジェクトを開くことも、JSON プロジェクトやプラグインを再読み込みすることもできません。先に保存パネルを閉じてください。React エントリの再読み込みでは、ページはそのまま残り、保存パネルを開いている間も再読み込みできます。**Export…** は選んだ内容を自分のプリセットファイルにも記録します（後述の「書き出しプリセット」）。そのファイルに書き込めなかったときは **Problems** タブの **Export presets** に表示され、書き出しはそのまま進みます。タイトルバーの **Cancel export** でキャンセルできます。応答を待っているプラグインがあれば、それも止められます。書き出しが終わると、完了の通知にサウンドトラックのラウドネスが表示されます。書き出し中に出た警告と注記（プレビューしていないフレームのフォントのフォールバックやプラグインの注記など）は、**Problems** タブに 1 つの項目として記録されます。それぞれ一度だけ、出た順に、コマンドラインの出力と同じ形で並びます。

**Save as preset…** は、ページで選んだ内容に名前を付けて、**This project** か **My presets** に保存します。まだ保存していないプロジェクトは、先に保存する必要があります。保存先に同じ名前のプリセットがあるとボタンは **Replace** になり、そのプリセットを置き換えます。名前入力欄で Enter キーを押しても保存できます。一方、**Export…** は常に書き出しを実行します。保存したプリセットは **Preset** で選んだときと同じく選択された状態になるため、そのあと **Container** を変えてもそのエンコーダーが残ります。**Export…** と同じく、確認中や設定が正しくないあいだは保存できず、その理由が表示されます。プリセットを選ぶと、そのコンテナ、エンコーダー、設定が入ります。そのあとでどれかを変えると、**Preset** は **None** に戻ります。古いバージョンのプラグインで保存したプリセットには、プラグインにもうない設定や、もう受け付けない値、なくなったコンポーネントが含まれていることがあります。ページはその設定を外すか、設定の既定値か既定のコンポーネントを使い、変えた内容をそれぞれ **Preset** の下に表示します。前回書き出したときの選択も同じように確かめ、その警告が前回の書き出しによるものであることをページに表示します。

## コマンドラインから

ディスプレイのない Linux で `celesta` に PATH が通っている場合は、`first-scene.tsx` があるプロジェクトフォルダで次のコマンドを実行します。

```sh title="React コンポジションの確認と書き出し"
celesta info --react first-scene.tsx --json
celesta export --react first-scene.tsx --frame 0 frame.png
celesta export --react first-scene.tsx output.mov
```

Linux の Docker イメージでは、これらのサブコマンドをイメージ名の直後に指定します。[Docker で統合 CLI を使う手順](https://github.com/celesta-studio/Celesta/blob/main/packaging/linux/README.md#unified-cli)も参照してください。

`celesta info` は描画せずにサイズ、フレームレート、長さ、React コンポジションを表示します。`celesta export` には `--list-components --check` を含め、単体のエクスポーターと同じ引数を渡せます。`celesta-exporter` と Docker イメージの既定のエントリポイントも、従来の引数のまま使えます。

書き出す前に `celesta doctor --json` を実行すると、Node.js、配置済みの React ランタイム、グラフィックスアダプタを確認できます。特定のソースと出力を確認するには、両方を指定します。

```sh title="ディスプレイのない環境で描画できるか確認"
celesta doctor --json --react first-scene.tsx --frame 0 frame.png
celesta doctor --json --react first-scene.tsx --from 0 --to 1 output.mov
```

ソースを指定すると、プロジェクトの `celesta.lock` に従って、実際に使用するメディアコンポーネントで描画します。一時出力は破棄され、指定した出力ファイルは作成も上書きもしません。動画ではコンポジション全体を確認するため、必要に応じて時間範囲を指定してください。JSON プロジェクトには Node.js は不要です。JSON モードでは `schemaVersion: 1`、全体の `status`、`checks.node`、`checks.graphics`、`checks.output` を含むレポートを 1 件出力します。各チェックの状態は `ok`、`error`、`skipped` のいずれかで、エラーには機械処理用の `code` が付きます。失敗時の終了コードは 0 以外です。

描画に失敗した場合は、必要なコーデックプラグインや単一フレームの指定方法など、診断に合った案内が `checks.output.hint` に入ることがあります。ディスプレイのない Linux 環境で `XDG_RUNTIME_DIR` が未設定の場合、`doctor` は専用の一時ディレクトリを使います。設定済みのディレクトリは変更しません。

アプリに同梱される単体のコマンドラインエクスポーターを使う場合は、OS に合ったコマンドを選んでください。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

以下は Celesta を `/Applications` にインストールした場合の例です。別の場所ならパスを変更してください。

```sh title="React コンポジションを書き出し"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react first-scene.tsx output.mp4
```

:::
:::tab[Windows]

PowerShell を使います。`C:\path\to\Celesta` を Celesta のインストール先または展開先に置き換えてください。インストーラーは Celesta を PATH に追加しません。

```sh title="React コンポジションを書き出し"
& "C:\path\to\Celesta\Celesta-export.exe" --react first-scene.tsx output.mp4
```

:::
::::

出力の拡張子で書き出すファイルの種類が決まります。`.mp4` は H.264 映像と AAC 音声、`.mov` と `.webm` は透過動画（後述の「透過動画」）、`.gif` はアニメーション GIF（後述の「アニメーション GIF」）、`.png`、`.jpg`、`.webp` は静止画（後述の「静止画とコンタクトシート」）です。既存の出力ファイルを置き換えるには `--overwrite` を追加します。`--from` と `--to` で時間範囲を指定できます。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="最初の 1 秒を書き出し"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --from 0 --to 1 --react first-scene.tsx section.mp4
```

:::
:::tab[Windows]

```sh title="最初の 1 秒を書き出し"
& "C:\path\to\Celesta\Celesta-export.exe" --from 0 --to 1 --react first-scene.tsx section.mp4
```

:::
::::

## 字幕ファイル

SRT や WebVTT の字幕ファイルは、`import` してから `parseSubtitles()` で読み込みます。結果は `{ from, durationInFrames, text }` の配列で、`Sequence` にそのまま渡せる形です。BOM、CRLF、複数行の字幕、`,` と `.` のどちらで区切ったミリ秒にも対応し、`<i>` などのタグは取り除きます。

```tsx title="SRT の字幕を描く"
import { Sequence, Subtitles, Text, parseSubtitles } from '@celesta.studio/react';
import captions from './captions.srt';

const cues = parseSubtitles(captions, { fps: 30 });

// コンポジションの中で
<Subtitles cues={cues} />
{cues.map((cue, index) => (
  <Sequence key={index} from={cue.from} durationInFrames={cue.durationInFrames}>
    <Text x={960} y={960} anchorX={0.5} anchorY={0.5}>{cue.text}</Text>
  </Sequence>
))}
```

`--subtitles` を付けると、動画と一緒に字幕ファイルを書き出します。拡張子が `.srt` なら SRT、`.vtt` なら WebVTT です。`<Subtitles>` で宣言した字幕と `<Dialogue>` の台詞が、表示されている間の時刻で入ります。`--from`/`--to` と組み合わせると、字幕の時刻も区間の開始を 0 として詰め、区間の外にはみ出す部分は切ります。

`'film.{lang}.srt'` のようなパスを指定すると、言語ごとに字幕ファイルを書き出します。`{lang}` のないパスに書き出せるのは 1 言語だけです。どちらの場合も、言語タグは前後の空白を除いて小文字にし、未指定または空のタグは `und` として扱います。字幕ファイルの出力先が重複する場合は、動画ファイルを出力先に保存したり既存の字幕を置き換えたりする前に失敗します。MCP の `export_video` で字幕だけを書き出す場合は `output` を省略し、`loudness`、`truePeak`、`peakHandling` は指定できません。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="字幕ファイルも書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react first-scene.tsx output.mp4 --subtitles output.srt
```

:::
:::tab[Windows]

```sh title="字幕ファイルも書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react first-scene.tsx output.mp4 --subtitles output.srt
```

:::
::::

時刻付きのデータを自分で書き出すときは `formatSubtitles(cues, { fps, format: 'srt' })` を使います。

## エンコーダーと設定を選ぶ

Celesta は動画を 3 つのメディアコンポーネントで書き出します。ファイルを書くマルチプレクサー（muxer）、映像エンコーダー、音声エンコーダーです。どれも `ffmpeg-x264/libx264` のように `<プラグイン>/<コンポーネント>` という名前を持ちます。出力の拡張子でマルチプレクサーが決まり、マルチプレクサーの既定のコーデックでエンコーダーが決まります。

| 拡張子 | マルチプレクサー | 映像エンコーダー | 音声エンコーダー |
| --- | --- | --- | --- |
| `.mp4`、`.m4v` | `ffmpeg/mp4` | `avfoundation/h264`（macOS）、`mediafoundation/h264`（Windows）、`ffmpeg-x264/libx264`（Linux） | `ffmpeg/aac`（AAC） |
| `.mov` | `ffmpeg/mov` | `ffmpeg/prores`（ProRes 4444） | `ffmpeg/pcm`（24 bit PCM） |
| `.webm` | `ffmpeg/webm` | `ffmpeg/vp9`（アルファ付き VP9） | `ffmpeg/opus`（Opus、48 kHz） |

`--list-components` は、インストールされているすべてのコンポーネントを種類とプラグインとともに一覧表示します。Celesta に組み込みの画像コンポーネント（`builtin/png` など。`built-in` と表示されます）も含まれ、これらは静止画だけを書き出します（後述の「静止画とコンタクトシート」）。`--check` を加えると、各プラグインにそのコンポーネントがこのコンピューターで使えるかを問い合わせます（プラグインを 1 回ずつ起動します）。`--describe <プラグイン/id>` は、1 つのコンポーネントの設定を、キーごとに型、既定値、選択肢または範囲とともに表示します。どちらも `--json` で JSON を出力し、ソースも出力も取りません。

`--video-encoder` と `--audio-encoder` はマルチプレクサーの既定とは別のエンコーダーを、`--muxer` は拡張子とは別のマルチプレクサーを選びます。そのマルチプレクサーが出力の拡張子を挙げていなくてもファイルは書き出され、`ffmpeg/webm does not write .mp4 files; the file is written as WebM anyway` のような警告が出ます。`--audio-encoder none` は音声のない動画を書き出します。`--audio-option` とは一緒に指定できません。マルチプレクサーが音声を受け付けず、音声エンコーダーも指定していないときも、`--audio-option` は指定できません。`--video-option key=value` と `--audio-option key=value` は選んだエンコーダーの設定を指定し、値はその設定の型で読まれます。複数の設定は繰り返して指定します。エンコーダーにないキーや受け付けない値は、描画を始める前に失敗します。Celesta の標準・追加 FFmpeg プラグインには、このリリースでは次の設定があります。書き出しページではそれぞれラベルで表示され、たとえば x264 の `preset` は **Speed preset**、`rateControl` は **Mode** です（インストールされているコンポーネントの設定は `--describe` で確認できます）。

| コンポーネント | キー | 値（既定値） |
| --- | --- | --- |
| `ffmpeg-x264/libx264` | `preset` | `ultrafast`、`superfast`、`veryfast`、`faster`、`fast`、`medium`、`slow`、`slower`、`veryslow`（`medium`） |
| | `rateControl` | 品質一定の `crf`、平均ビットレートの `vbr`（`crf`） |
| | `crf` | 0〜51、`rateControl=crf` のとき。小さいほど高画質・大容量（18） |
| | `bitrate` | ビット毎秒、`rateControl=vbr` のとき（8000000） |
| | `bitDepth` | `8`、または 10 bit の H.264（High 10）の `10`（`8`） |
| | `tune` | `film` や `animation` などの x264 の tune（なし） |
| `ffmpeg/prores` | `profile` | `4444`、またはアルファのない 422 HQ の `hq`（`4444`） |
| `ffmpeg/vp9` | `crf` | 0〜63（20） |
| | `alpha` | `true` または `false`（`true`） |
| `ffmpeg/aac`、`ffmpeg/opus` | `bitrate` | 32000〜512000 ビット毎秒（192000） |
| `ffmpeg/pcm` | `format` | `s16le`、`s24le`、`f32le`（`s24le`） |

マルチプレクサーは既定の設定のままです。MP4 と MOV は `faststart` 付きで書き出し、インデックスを先頭に置くので、ブラウザはダウンロードが終わる前に再生を始められます。

`veryfast` などの速い x264 のプリセットは、画質をほぼ保ちながらエンコード時間を短縮しますが、ファイルは大きくなる傾向があります。`bitDepth=10` は暗いグラデーションをより滑らかに保てますが、再生できる環境は限られます。`--render-quality draft` は拡大した文字の再描画を省略して動きの確認を速くします。仕上がりの確認には既定の `final` を使ってください。エンコーダーが YUV を受け取り、描画がソフトウェアでないときは、Celesta が GPU で RGB から YUV に変換します。それ以外ではエンコーダーが変換します。

すべての動画の書き出しは、リミテッドレンジの BT.709 です。変換は GPU で行い、エンコーダーが RGB を受け取るときはエンコーダーが行います。ファイルにはそのことを示すタグ（H.264 の VUI、MP4 と MOV の `colr`、WebM の `Colour`）が付くので、プレーヤーは描画どおりの色で表示します。以前のリリースは、タグのない MP4 を BT.601 の係数で書き出していたため、HD を BT.709 とみなすプレーヤーでは色がわずかにずれて見えました。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="速いプリセットで書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --video-encoder ffmpeg-x264/libx264 --video-option preset=veryfast --video-option crf=18 first-scene.tsx draft.mp4
```

```sh title="インストール済みのコンポーネントを一覧にする"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --list-components --check
```

:::
:::tab[Windows]

```sh title="速いプリセットで書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --video-encoder ffmpeg-x264/libx264 --video-option preset=veryfast --video-option crf=18 first-scene.tsx draft.mp4
```

```sh title="インストール済みのコンポーネントを一覧にする"
& "C:\path\to\Celesta\Celesta-export.exe" --list-components --check
```

:::
::::

MCP の `export_video` ツールと `@celesta.studio/exporter` は、同じ選択を `muxer`、`videoEncoder`（`{ "id": "ffmpeg-x264/libx264", "options": { "preset": "veryfast", "crf": 18 } }`）、`audioEncoder`（同じ形、または `"none"`）で受け取り、書き出しプリセットを `preset` と `presetFile` で受け取ります（後述の「書き出しプリセット」）。MCP は各オプションの型を確かめるので、`crf` は数値で渡します。パッケージはオプションを `--video-option` と `--audio-option` のテキストとしてエクスポーターに渡し、コマンドラインと同じく各設定の型で読むので、`"18"` でも受け付けます。MCP の `list_components` と `describe_component` ツール、パッケージの `listComponents()` と `describeComponent()` で、コンポーネントを一覧にしたり、その設定を確認したりできます。

## 書き出しプリセット

書き出しプリセットは、コンテナ、エンコーダー、その設定の組み合わせに名前を付けたものです。プリセットは `export-presets.json` という名前のファイルに、2 か所で保存されます。

- 自分のプリセットは、Celesta の設定フォルダ（`settings.json` と同じ場所）にあります。macOS では `~/Library/Application Support/Celesta`、Windows では `%APPDATA%\Celesta`、それ以外では `$XDG_CONFIG_HOME/celesta`（既定では `~/.config/celesta`）です。
- プロジェクトのプリセットは、プロジェクトのルート（`celesta.config.json` のあるフォルダ、なければコンポジションのあるフォルダ）にあります。プロジェクトのリポジトリに含めて管理できるため、CI での書き出しにもそのまま利用できます。

どちらもアプリの **Save as preset…** で書き込めるほか、手で書くこともできます。書き直したファイルはアクセス権をそのまま保ち（新しいファイルは macOS と Linux では誰でも読める `0644` になります）、シンボリックリンクのファイルはリンク先に書き込まれます。

```json title="export-presets.json"
{
  "version": 1,
  "presets": [
    { "name": "YouTube 1080p",
      "muxer": "ffmpeg/mp4",
      "video": { "component": "ffmpeg-x264/libx264", "options": { "crf": 18, "preset": "slow" } },
      "audio": { "component": "ffmpeg/aac", "options": { "bitrate": 192000 } } },
    { "name": "Silent", "muxer": "ffmpeg/mp4", "audio": "none" }
  ],
  "default": "YouTube 1080p"
}
```

コンポーネントは `<プラグイン>/<コンポーネント>` で指定し、`"audio": "none"` は音声を入れません。プリセットで省いた部分は既定のままです。`muxer` がなければ出力の拡張子で決まり、`component` がなければマルチプレクサーの既定のエンコーダーが、プリセットに `options` があればそれとともに使われます（下のように自分でエンコーダーを指定したときを除きます）。`options` には既定値と違う設定だけを書けば十分です。**Save as preset…** もそれだけを保存するので、変えていない設定はプラグインがのちに既定値を変えるとそれに従います。`"default"` を持てるのはプロジェクトのファイルだけです。自分のファイルには、アプリで前回書き出したときの選択も `"last"` として残ります。`version` は `1` です。

`--preset <名前>` でプリセットを使って書き出します。名前は `--preset-file <パス>` で指定したファイル、プロジェクトのファイル、自分のファイル、インストール済みメディアプラグインのマニフェスト（`media.presets`）が提供するプリセットの順に探し、最初に見つかったものを使います。プロジェクトや自分のファイルに同じ名前のプリセットがあれば、プラグイン提供のプリセットより優先されます。プロジェクトのプリセットが自分のプリセットと同じ名前のときは、自分のほうが隠れることを警告します。どこにもない名前はエラーコード `unknown_preset` で失敗します。x264 のプリセットは書き出しプリセットではなく上の設定です。`--preset veryfast` は `unknown_preset` で失敗します。代わりに `--video-encoder ffmpeg-x264/libx264 --video-option preset=veryfast` を使います。`--json` を付けないときは、エラーのヒントはメッセージのあとの `hint:` の行に表示されます。`--preset-file` のファイルがないか、プリセットファイルでないときは、引数の誤りとして拒否されます。

標準の `ffmpeg` メディアプラグインのマニフェスト（`media.presets`）には、主要な動画プラットフォーム向けの 5 つの公式 MP4 プリセットが含まれています。いずれも `ffmpeg/mp4` を指定し、映像・音声エンコーダーのコンポーネント名は省いているため、実行環境の既定の H.264/AAC エンコーダー（macOS は `avfoundation/h264`、Windows は `mediafoundation/h264`、Linux は `ffmpeg-x264/libx264`、音声はいずれも `ffmpeg/aac`）と平均ビットレート制御（ネイティブエンコーダーでは `bitrate`、x264 では `vbr`）で書き出されます。

| プリセット名 | 映像ビットレート | 音声ビットレート | 備考 |
| --- | --- | --- | --- |
| `YouTube 1080p` | 8 Mbps | 384 kbps | YouTube 公式推奨アップロード設定の 1080p SDR（24〜30 fps）・ステレオ音声基準 |
| `YouTube Shorts` | 8 Mbps | 384 kbps | 1080p と同じ H.264/AAC 基準（縦長 1080×1920 などの解像度はコンポジション側で設定） |
| `TikTok` | 8 Mbps | 192 kbps | TikTok 公式の 1080p H.264/AAC MP4 推奨仕様の範囲内（アップロード経路により最大 287.6 MB〜4 GB） |
| `Instagram Reels` | 8 Mbps | 128 kbps | Instagram 公式の Reels 仕様（H.264 MP4・AAC 128 kbps・VBR）基準 |
| `niconico` | 12 Mbps | 320 kbps | ニコニコ動画の 1080p 推奨投稿仕様（H.264 12 Mbps・AAC ステレオ 320 kbps）基準 |

ほかのフラグはプリセットより優先されます。`--muxer`、`--video-encoder`、`--audio-encoder` はプリセットのコンポーネントを置き換え、`--video-option` と `--audio-option` は指定したキーの値を置き換えます。プリセットの設定は、保存したときのエンコーダーにだけ使われます。プリセットがエンコーダーを指定しているときは、`--video-encoder`（または `--audio-encoder`）で同じエンコーダーを指定すれば設定は残り、別のエンコーダーを指定すれば使われません。プリセットがエンコーダーを指定していないときは、自分でもエンコーダーを指定しない場合に限り、マルチプレクサーの既定のエンコーダーに設定が使われます。既定と同じエンコーダーであっても、指定すると使われません。プリセットのマルチプレクサーが出力の拡張子を挙げていないときも、`--muxer` と同じ警告を出してそのまま書き出します。

動画の書き出しで `--preset` も、`--muxer`、`--video-encoder`、`--audio-encoder` のどれも指定しないときは、プロジェクトのファイルに `default` があればそのプリセットを使います。`--audio-encoder none` もこのフラグに含まれます。一方、`--video-option` と `--audio-option` だけなら既定のプリセットの上に重ねて使われます。`default` の名前のプリセットがどのファイルにもインストール済みメディアプラグインにもないときは `unknown_preset` で失敗します。読めない、JSON として正しくない、`version` が違うプリセットファイルは `invalid_presets` で失敗しますが、失敗するのは、そのファイルからプリセットを探す必要がある書き出しだけです。自分のファイルが壊れていても、既定のプリセットのないプロジェクトをプリセットを指定せずに書き出すときや、プリセット（または既定のプリセット）がプロジェクトのファイルで見つかるときは影響しません。後者では、同じ名前のプリセットがあるか自分のファイルを確かめられなかったことを警告して、そのまま書き出します。

古いバージョンのプラグインで保存したプリセットには、エンコーダーにもうない設定、もう受け付けない値、なくなったかここでは使えないコンポーネントが含まれていることがあります。そのプリセットでも書き出しは止まりません。その設定を外すか、設定の既定値か既定のコンポーネント（プリセットのそのコンポーネント向けの設定は使わずに）を使い、それぞれをコマンドラインと `--json` の結果の `warnings` で警告します。`--video-option` や `--audio-option` で自分で指定した値は、これまでどおり `invalid_option` で失敗します。ただし、音声を入れないプリセット（`"audio": "none"` で、`--audio-encoder` も指定しないとき）での `--audio-option` は、プリセットが音声を入れないことを警告して無視します。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="プリセットで書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --preset "YouTube 1080p" first-scene.tsx output.mp4
```

:::
:::tab[Windows]

```sh title="プリセットで書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --preset "YouTube 1080p" first-scene.tsx output.mp4
```

:::
::::

MCP の `export_video` ツールと `@celesta.studio/exporter` は `preset` と `presetFile` を受け取り、同じ順に探します。プロジェクトの既定のプリセットも同じ場合に使い、結果には同じ警告が入ります。

## macOS の AVFoundation コンポーネント

macOS 版のアプリには `avfoundation` メディアプラグインも同梱されています。Apple の VideoToolbox と AudioToolbox で（Mac にメディアエンジンがあればそれを使って）エンコードし、AVFoundation で MP4 と MOV のファイルを書きます。H.264 は MP4 の既定エンコーダーになり、ユーザーが追加した x264 より優先されます。マルチプレクサーと AAC の既定は FFmpeg のままです。それ以外のコンポーネントは、`--muxer`、`--video-encoder`、`--audio-encoder` や書き出しプリセット（`"muxer": "avfoundation/mp4"`、`"video": { "component": "avfoundation/hevc" }`）で名前を指定したときだけ使われます。FFmpeg のコンポーネントと組み合わせることもでき、`--video-encoder avfoundation/hevc` だけを指定すると、VideoToolbox の HEVC を `ffmpeg/mp4` に `ffmpeg/aac` と一緒に書きます。このプラグインは macOS 専用で、Windows と Linux にはありません。

| コンポーネント | 種類 | 書き出すもの |
| --- | --- | --- |
| `avfoundation/h264` | 映像エンコーダー | H.264 |
| `avfoundation/hevc` | 映像エンコーダー | HEVC（8 bit または 10 bit） |
| `avfoundation/prores` | 映像エンコーダー | アルファ付きの ProRes 4444、または 422 HQ |
| `avfoundation/aac` | 音声エンコーダー | 固定ビットレートの AAC |
| `avfoundation/mp4` | マルチプレクサー | `.mp4` と `.m4v`。H.264 または HEVC と、AAC。既定は `avfoundation/h264` と `avfoundation/aac` |
| `avfoundation/mov` | マルチプレクサー | `.mov`。H.264、HEVC、ProRes のいずれかと、AAC または PCM。既定は `avfoundation/prores`（4444）と `avfoundation/aac` |

Apple M4 では、VideoToolbox の H.264 と HEVC は、4K の作品を既定の設定の x264 の約 3 倍の速さで書き出しました。それぞれの既定の設定では、H.264 のファイルは x264 より約 10〜20% 大きく画質はわずかに低く、HEVC のファイルはほぼ同じ画質で約 15〜30% 小さくなりました。ただし、HEVC は H.264 より再生できる機器が限られます。

このリリースでの設定は次のとおりです（`--describe avfoundation/hevc` でも確認できます）。

| コンポーネント | キー | 値（既定値） |
| --- | --- | --- |
| `avfoundation/h264` | `profile` | `high`、`main`、`baseline`（`high`） |
| | `rateControl` | 品質一定の `quality`、平均ビットレートの `bitrate`（`quality`） |
| | `quality` | 0〜100、`rateControl=quality` のとき。大きいほど高画質・大容量（70） |
| | `bitrate` | ビット毎秒、100000 以上、`rateControl=bitrate` のとき（8000000） |
| | `keyframeInterval` | 1〜1000、キーフレームの間隔の最大フレーム数（250） |
| | `bFrames` | `true` または `false`。フレームを並べ替えると圧縮率が上がります。デコードできないプレーヤー向けには無効にします（`true`）。Baseline では常に使いません |
| | `hardware` | Mac にメディアエンジンがあればそれを使う `true`、または VideoToolbox のソフトウェアエンコーダーを使う `false`（`true`） |
| `avfoundation/hevc` | `rateControl`、`quality`、`bitrate`、`keyframeInterval`、`bFrames`、`hardware` | `avfoundation/h264` と同じ |
| | `bitDepth` | Main の `8`、または Main 10 の `10`（`8`） |
| `avfoundation/prores` | `profile` | `4444`、またはアルファのない 422 HQ の `hq`（`4444`） |
| `avfoundation/aac` | `bitrate` | 32000〜320000 ビット毎秒（192000） |

`hardware=true` でも、仮想マシンの Mac のようにそのコーデックのメディアエンジンがないときは、VideoToolbox はソフトウェアエンコーダーを使います。VideoToolbox のソフトウェアの H.264 エンコーダーには品質一定のモードがないため、`hardware=false` の `avfoundation/h264` には `rateControl=bitrate` が必要です。既定の `rateControl=quality` のままだと、エラーコード `invalid_option` で失敗します。ソフトウェアの HEVC エンコーダーは、どちらのレート制御も 10 bit も使えます。Apple M4 では、ソフトウェアの HEVC エンコーダーはメディアエンジンの約 10 倍（既定の設定の x264 よりも長い）時間がかかり、ファイルはほぼ同じ画質で約 11% 小さくなりました。ソフトウェアの H.264 エンコーダーは、メディアエンジンと同じビットレートで、1080p ではほぼ同じ時間、4K では約 1.7 倍の時間がかかり、画質はわずかに低くなりました。

AudioToolbox が受け付けるビットレートは、サンプルレートとチャンネル数によってこの範囲より狭くなります。44.1 kHz と 48 kHz では、モノラルが 32000〜256000、ステレオが 64000〜320000 で、それより低いレートではさらに狭くなります。範囲外のビットレートは、音声をミックスし終えてエンコーダーを開くときにエラーコード `invalid_option` で失敗し、メッセージに範囲が示されます。既定値の 192000 は、32 kHz 未満のステレオと 44.1 kHz 未満のモノラルでは高すぎるため、そのレートでミックスする音声には低い `bitrate` を指定します。マルチプレクサーは FFmpeg のものと同じく既定の設定（`faststart` など）のままです。

`avfoundation/mov` は、PCM を書く `ffmpeg/mov` と違い、既定で AAC を書きます。PCM にするには `--audio-encoder ffmpeg/pcm` を指定します。`--loop` はどちらのマルチプレクサーでも使えます。先頭に入れた音声と AAC 自体の遅延は隠されるので、FFmpeg を使うプレーヤーでも Apple のプレーヤーでも、同じサンプルから音声が再生されます。色は FFmpeg と同じく、リミテッドレンジの BT.709 で、タグも付きます。Mac の VideoToolbox にそのコーデックのエンコーダーがないときは、コンポーネントはこの Mac では使えないと答え（`VideoToolbox has no HEVC encoder on this Mac`）、指定するとエラーコード `component_unavailable` で失敗します。どれが使えるかは `--list-components --check` で確認できます。

このプラグインには、MP4、MOV、M4A のファイルを読むデコーダー `avfoundation/avfoundation` もあります。FFmpeg のデコーダーが先に読むので、これが読むのは FFmpeg が読めないファイルだけです（`ffmpeg` プラグインをオフにしたときは、これらのファイルをすべて読みます）。色は AVFoundation 自身の変換で BT.709 にするため、HDR の動画は FFmpeg のデコーダーのようなトーンマッピングを通らず、見え方が異なることがあります。

```sh title="VideoToolbox で HEVC を書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --muxer avfoundation/mp4 --video-encoder avfoundation/hevc --video-option quality=80 --audio-option bitrate=256000 first-scene.tsx output.mp4
```

MCP の `export_video` ツールと `@celesta.studio/exporter` も同じ名前を受け取ります。`"muxer": "avfoundation/mp4"`、`"videoEncoder": { "id": "avfoundation/hevc", "options": { "quality": 80 } }` のように指定します。

## Windows の Media Foundation コンポーネント

Windows 版のアプリには `mediafoundation` メディアプラグインも同梱されています。Windows 自身の Media Foundation で（Windows が GPU の映像エンコーダーを使えるときはそれを使って）H.264、HEVC、AAC をエンコードします。マルチプレクサーは持たず、エンコーダーはほかのプラグインのコンテナに書きます。コンテナはいつもどおり出力の拡張子で決まり（`.mp4` なら `ffmpeg/mp4`、`.mov` なら `ffmpeg/mov`）、`--muxer` でも指定できます。H.264 は MP4 の既定エンコーダーになり、ユーザーが追加した x264 より優先されます。マルチプレクサーと AAC の既定は FFmpeg のままです。それ以外のコンポーネントは、`--video-encoder` と `--audio-encoder` や書き出しプリセット（`"video": { "component": "mediafoundation/hevc" }`）で名前を指定したときだけ使われます。`--video-encoder mediafoundation/hevc` だけを指定すると、Media Foundation の HEVC を `ffmpeg/mp4` に `ffmpeg/aac` と一緒に書きます。アプリの書き出しページでも、映像と音声のエンコーダーの中に表示されます。このプラグインは Windows 専用で、macOS と Linux にはありません。

| コンポーネント | 種類 | 書き出すもの |
| --- | --- | --- |
| `mediafoundation/h264` | 映像エンコーダー | H.264 |
| `mediafoundation/hevc` | 映像エンコーダー | HEVC（8 bit または 10 bit） |
| `mediafoundation/aac` | 音声エンコーダー | 44.1 kHz または 48 kHz の AAC |

NVIDIA GeForce RTX 4070 では、GPU の H.264 と HEVC のエンコーダーは、4K の作品を既定の設定の x264 の約 2 倍の速さで書き出しました。それぞれの既定の設定では、ファイルは x264 より約 15% 小さく画質はわずかに低く、1080p ではほぼ同じ大きさでした。Microsoft のソフトウェアエンコーダー（`hardware=false`）は GPU のものより時間がかかり、ファイルは x264 より 10〜54% 大きくなりました。

このリリースでの設定は次のとおりです（`--describe mediafoundation/hevc` でも確認できます）。

| コンポーネント | キー | 値（既定値） |
| --- | --- | --- |
| `mediafoundation/h264` | `profile` | `high`、`main`、`baseline`（`high`） |
| | `rateControl` | 品質一定の `quality`、平均ビットレートの `bitrate`（`quality`） |
| | `quality` | 0〜100、`rateControl=quality` のとき。大きいほど高画質・大容量で、0 は Microsoft のエンコーダーが受け付ける最低の 1 として扱います（70） |
| | `bitrate` | ビット毎秒、100000 以上、`rateControl=bitrate` のとき（8000000） |
| | `keyframeInterval` | 1〜1000、キーフレームの間隔の最大フレーム数（250） |
| | `bFrames` | `true` または `false`。フレームを並べ替えると圧縮率が上がります。デコードできないプレーヤー向けには無効にします（`true`）。Baseline では常に使いません |
| | `hardware` | Windows が GPU のエンコーダーを使えるときにそれを使う `true`、または Microsoft のソフトウェアエンコーダーを使う `false`（`true`） |
| `mediafoundation/hevc` | `rateControl`、`quality`、`bitrate`、`keyframeInterval`、`bFrames`、`hardware` | `mediafoundation/h264` と同じ |
| | `bitDepth` | Main の `8`、または Main 10 の `10`（`8`） |
| `mediafoundation/aac` | `bitrate` | `96000`、`128000`、`160000`、`192000` ビット毎秒のいずれか（`192000`） |

`bFrames` はフレームの並べ替えを求める設定で、NVIDIA のものなど並べ替えられないエンコーダーは、並べ替えずに映像を書きます。GPU のエンコーダーが指定した `rateControl` を受け付けないときは、Windows が挙げる次のエンコーダーを使い、最後は Microsoft のソフトウェアエンコーダーになります。Windows のソフトウェアの HEVC エンコーダーは Microsoft Store の HEVC ビデオ拡張機能に含まれていて 8 bit のみなので、10 bit の HEVC には GPU のエンコーダーが必要です。`bitDepth=10` と `hardware=false` を指定すると、エラーコード `component_unavailable` で失敗します。AAC は 16 bit のサンプルから、モノラルまたはステレオ、44.1 kHz または 48 kHz でエンコードします。ほかのレートでミックスする音声は 48 kHz でエンコードします。

`--loop` はこれらのエンコーダーでも使えます。先頭に入れた音声と、`mediafoundation/aac` が最初に入れる短い無音は、FFmpeg の AAC の遅延と同じく MP4 の edit list で隠します。色は FFmpeg と同じく、リミテッドレンジの BT.709 で、タグも付きます。Microsoft のソフトウェアエンコーダーは H.264 と HEVC のストリーム自体にこのタグを書かないので、プラグインが書き加えます。Windows にそのコーデックのエンコーダーがないときは、コンポーネントはこのコンピューターでは使えないと答え（`Media Foundation has no HEVC encoder on this system; install a GPU driver with one or the HEVC Video Extensions`）、指定するとエラーコード `component_unavailable` で失敗します。どれが使えるかは `--list-components --check` で確認できます。Media Foundation 機能がインストールされていない Windows Server や、Media Feature Pack がインストールされていない N エディションの Windows では、どれも使えません。

このプラグインには、MP4、MOV、M4A のファイルを読むデコーダー `mediafoundation/mediafoundation` もあります。FFmpeg のデコーダーが先に読むので、これが読むのは FFmpeg が読めないファイルだけです（`ffmpeg` プラグインをオフにしたときは、これらのファイルをすべて読みます）。色は Media Foundation 自身の変換によるため、HDR の動画は FFmpeg のデコーダーのようなトーンマッピングを通らず、見え方が異なることがあります。また、アルファチャンネルは破棄されます。

```sh title="Media Foundation で HEVC と AAC を書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --video-encoder mediafoundation/hevc --video-option quality=80 --audio-encoder mediafoundation/aac --audio-option bitrate=160000 first-scene.tsx output.mp4
```

MCP の `export_video` ツールと `@celesta.studio/exporter` も同じ名前を受け取ります。`"videoEncoder": { "id": "mediafoundation/hevc", "options": { "quality": 80 } }`、`"audioEncoder": { "id": "mediafoundation/aac", "options": { "bitrate": "160000" } }` のように指定します。AAC の `bitrate` は選択肢なので、MCP では文字列で渡します。

## 繰り返し再生する動画

Shorts や TikTok は動画を繰り返し再生します。最後のフレームが最初のフレームへつながる動画では、`--loop` を付けて音もつながるようにします。AAC のエンコーダーは無音からエンコードを始めるため、付けないと最初のフレームのキックなどの立ち上がりが約 10 ms にじみ、繰り返すたびにそれが再生されます。`--loop` を付けると、エンコーダーは先にサウンドトラックの末尾をエンコードし、その分は MP4 の edit list で隠します。音声の長さは映像とちょうど同じままです。サウンドトラック自体はループしている必要があり、末尾からはみ出す響きは先頭に重ねておきます。`--loop` はどの動画にも付けられます。MP4 と MOV はその分を隠し、WebM のようにそれを隠せないマルチプレクサーでは `--loop` は何も変えません。`.mov` の PCM 音声にはエンコーダーの遅延がないので、付けなくてもつながります。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="繰り返し再生する動画を書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --loop first-scene.tsx loop.mp4
```

:::
:::tab[Windows]

```sh title="繰り返し再生する動画を書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --loop first-scene.tsx loop.mp4
```

:::
::::

## 配信・放送向けのラウドネス

配信サービスはどの動画もおおむね同じ音量で再生します。YouTube ではおよそ -14 LUFS で、大きすぎる動画は下げられ、小さすぎる動画は小さいまま再生されます。動画の書き出しでは毎回、サウンドトラック全体の統合ラウドネス（ITU-R BS.1770。FFmpeg の `ebur128` フィルタと同じ測り方）とトゥルーピークを測定します。コマンドラインでは `export complete` のあとに表示され、アプリでは書き出しの完了時に表示され、`--json` の結果にも含まれます。

`--loudness` を付けると、サウンドトラックを目標値に合わせます。値は -70 から -5 までの LUFS、`streaming`（-14）、`broadcast`（-23、EBU R128）のいずれかです。ミックス全体に 1 つのゲインを掛けるので、ミックスしたバランスは変わりません。ゲインによってトゥルーピークが `--true-peak`（既定は -1 dBTP、-9 から 0 まで）を超える箇所では、リミッターがピークをその値に抑えます。`--peak-handling lower` を付けると、代わりに最も大きいピークが上限に届いたところでゲインを止めます。サウンドトラックは目標より小さくなりますが、それ以外は手を加えません。このときは、実際のラウドネス値を警告で伝えます。無音のサウンドトラックや 0.4 秒より短いものには統合ラウドネスがないため、そのまま書き出します。同じプロジェクトからは毎回同じ音声が書き出されます。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="配信向けのラウドネスで書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --loudness streaming first-scene.tsx output.mp4
```

:::
:::tab[Windows]

```sh title="配信向けのラウドネスで書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --loudness streaming first-scene.tsx output.mp4
```

:::
::::

ラウドネスは、エンコードする前のサウンドトラックで測定・調整します。`.mov` の PCM ではその値がそのまま保たれます。AAC（`.mp4`）と Opus（`.webm`）では、ラウドネスが 0.1 LU 程度、トゥルーピークが上下に 0.5 dB 程度動くため、既定の -1 dBTP がファイルでは -0.5 dBTP 程度になることがあります。余裕が必要なら `--true-peak -2` を指定します。アプリでは書き出しページの **Loudness** で、配信向けか放送向けの目標値を -1 dBTP のリミッター付きで指定できます。それ以外の目標値や上限、`--peak-handling lower` を使うには、コマンドライン、MCP の `export_video` ツール、`@celesta.studio/exporter` を使います。

## アニメーション GIF

出力を `.gif` にすると、README や投稿に載せる短いループ向けのアニメーション GIF を書き出します。Celesta が組み込みのエンコーダー `builtin/gif` とマルチプレクサー `builtin/gifFile` で自分で書くので、メディアプラグインは要りません。GIF には音声がないため、サウンドトラックは含まれず、`--loudness` を付けると音声がない旨の警告が出ます。アプリでは書き出しページの **Container** で **GIF · Built-in** を選び、設定は **Video** セクションにあります。

```sh
Celesta-export --react loop.tsx loop.gif
Celesta-export --react loop.tsx loop.gif --video-option scale=50 --video-option frameRate=25
Celesta-export --react badge.tsx badge.gif --video-option transparent=true
```

| 設定 | 値 | 既定 |
| --- | --- | --- |
| `frameRate` | `source`、`50`、`30`、`25`、`24`、`20`、`15`、`12`、`10`、`5` | `source`：50 fps まではすべてのフレーム、それを超えると 2 枚（3 枚…）に 1 枚 |
| `scale` | 1〜100（%） | 100 |
| `palette` | `global`（GIF 全体で 1 つ）、`frame`（フレームごと） | `global` |
| `colors` | 2〜256 | 256（うち 1 色は透明用） |
| `dither` | `true`、`false` | `true`（Floyd–Steinberg） |
| `plays` | 0〜65536（0 で無限ループ） | 0 |
| `transparent` | `true`、`false` | `false` |

- GIF はフレームの長さを 1/100 秒単位で持ち、ブラウザは 2/100 秒より短いフレームを 10/100 秒で再生します。そのため GIF は最大 50 fps で、前のフレームから 2/100 秒未満のフレームは残しません。表示時間は各フレームの時刻で丸めるので、30 fps では 3/100 秒と 4/100 秒が交互になり、GIF の長さはコンポジションと同じになります。
- 前のフレームと同じフレームは前のフレームにまとめられます（そのぶん長く表示されます）。`palette=global` では各フレームに変わった矩形だけを保存するので、動かない背景はほとんど容量を使いません。`palette=frame` では各フレームを丸ごと保存します。変わっていないピクセルでも、フレームごとのパレットでは前のフレームと違う色になるためです。
- フレームの色がパレットに収まる数ならその色をそのまま使い、収まらなければパレットをピクセルから学習します（NeuQuant）。`palette=global` はフレーム間で色が安定し、ファイルも最小になりますが、最後まですべてのフレームをメモリーに保持します。`palette=frame` はフレームを来た順に書き、色が変わっていくシーンに向きます。
- `scale` はコンポジションに対する GIF の大きさです（等倍で描画してから縮小します）。GIF の一辺は最大 65535 ピクセルです。
- `transparent=true` にすると、何も描かれていない領域が透明になります。GIF の透明は 1 bit なので、アルファが 128 未満のピクセルは透明、それ以外は不透明になり、柔らかい縁は硬くなります。このとき各フレームは前のフレームを消去し、フレーム全体が保存されます。
- 音声のない GIF では `--loop` は何も変えません。繰り返すかどうかは `plays` で決まります。
- GIF が長い・大きい（30 秒超、または全フレームで 1 億ピクセル超）とき、グローバルパレットが 1 GB を超えるフレームを保持するときは警告が出ます。`scale` や `frameRate` を下げるか、`--from` と `--to` で範囲を絞ってください。
- プリセットでもほかの出力と同じように指定できます：`{ "name": "README loop", "muxer": "builtin/gifFile", "video": { "options": { "scale": 50, "frameRate": "25" } } }`。`--describe builtin/gif` で設定の一覧が見られ、`--json` の結果の映像は `{"component": "builtin/gif", "codec": "gif"}` です。
- アニメーション WebP と APNG はまだ書き出せません。`.webp` と `.png` には引き続きフレームの指定が必要です。

## 透過動画

動画の形式は拡張子で決まります。`.mp4` は上記のとおり H.264 映像と AAC 音声です。`.mov` は ProRes 4444（`yuva444p10le`）と 24 bit PCM 音声、`.webm` はアルファ付きの VP9（`yuva420p`、CRF 20）と 48 kHz の Opus 音声です。アプリでは書き出しページの **Container** で **QuickTime** か **WebM** を選びます。コマンドラインでは、上記と同じコマンドの出力を `overlay.mov` や `overlay.webm` にします。アルファを残すかどうかはエンコーダーが決めます。ProRes 4444 と VP9 は、`--video-option profile=hq` や `--video-option alpha=false` を指定しない限りアルファを残し、H.264 は残しません。

何も描かれていない領域だけが透明になるため、フレーム全体を覆うレイヤー（全面の背景など）があると出力は不透明になります。アルファはストレート（非乗算済み）で、色は BT.709（リミテッドレンジ）に変換されてタグ付けされます。

Celesta は[メディアプラグイン](/ja/docs/plugins/#メディアプラグイン)でエンコードします。プラグインの FFmpeg のビルドに動画に必要なエンコーダーがない場合、または追加のエンコーダープラグインがない場合（H.264 はネイティブのエンコーダーか `ffmpeg-x264` が必要）、書き出しはエラーコード `component_unavailable` で、その理由とともに失敗します。メディアプラグインがない場合は、その拡張子を書けるマルチプレクサーがないため、プラグインのインストール方法のヒント付きで `unsupported_output` で失敗します。

リリースとレジストリの Linux 版 `ffmpeg-x264` 0.10.0 は、Ubuntu 22.04 x86-64 に付属するものより新しい glibc が必要です。利用できるバージョンが 0.10.0 なら、その環境で[ソースからプラグインをビルド](/ja/docs/build-from-source/)してください。

## 静止画とコンタクトシート

`--frame`/`--frames` で、0 から始まるフレーム番号を指定します。複数指定すると `check-000090.png` のような名前で保存されます。`--every N` は `--from`/`--to` の範囲（省略時は全体）から N フレームごとと最後のフレームを選びます。`--contact-sheet` を加えると、番号付きの一覧画像を作成できます。列数は `--columns`、各画像の幅は `--tile-width` で指定します。フレーム番号の直接指定は `--every`、`--from`、`--to` と併用できません。

画像の形式は拡張子で決まります。書き出すのは Celesta に組み込みの画像コンポーネントなので、静止画にはメディアプラグインは要りません。`.png` は可逆圧縮の PNG（`builtin/png`）、`.jpg` と `.jpeg` は JPEG（`builtin/jpeg`）、`.webp` は WebP（`builtin/webp`）で、後述の `lossless=true` を指定しない限り非可逆圧縮です。JPEG と WebP はファイルが小さく、サムネイルに向きます。`--quality` で品質を 1〜100（既定値 90）の範囲で指定でき、PNG には指定できません。既定では、フレームは MP4 と同じ不透明な背景の上に描くため、透過チャンネルを持たない JPEG でも失われるものはありません。PNG と WebP は、後述の `transparent=true` で透過を残せます。コンタクトシートは一辺 16384 ピクセルまでで、それより大きいものは描画前に `invalid_selection` で失敗します。WebP は一辺 16383 ピクセルまでのため、幅か高さが 16384 ピクセルの WebP のシートも、描画前に `invalid_option` で失敗します。

`--video-option key=value` で、動画のエンコーダーと同じように画像エンコーダーの設定を指定できます。設定は `--describe builtin/png` などで確認できます。

| コンポーネント | キー | 値（既定値） |
| --- | --- | --- |
| `builtin/png` | `compression` | `none`、`fastest`、`fast`、`balanced`、`high`。どれも可逆圧縮で、小さいファイルほど書き出しに時間がかかります（`balanced`） |
| | `depth` | `8`、または 16 bit の PNG の `16`（`8`）。コンタクトシートは 8 bit のみです |
| | `transparent` | `true` で背景を透明のままにします（`false`） |
| `builtin/jpeg` | `quality` | 1〜100、`--quality` と同じです（90） |
| `builtin/webp` | `lossless` | `true` で可逆圧縮の WebP にします（`false`） |
| | `quality` | 1〜100、`--quality` と同じです。可逆圧縮でないとき（90） |
| | `transparent` | PNG と同じです（`false`） |

品質は `--quality` か `--video-option quality=` のどちらか一方で指定します。`transparent=true` にすると、透過動画と同じように、何も描かれていない領域が透明のまま残ります。アルファはストレート（非乗算済み）で、フレーム全体を覆うレイヤーがあると画像は不透明になります。JPEG には透過チャンネルがないため、この設定はありません。コンタクトシートでは透明な領域がグレーの市松模様の上に表示され、シート自体は不透明です。

メディアプラグインは、ほかの画像形式や、これらの形式を書く独自のコンポーネントを追加できます。Celesta がそれを使うのは、`--muxer` と `--video-encoder` で名前を指定したときだけです。`builtin/image` のように 1 枚の画像を書き出すマルチプレクサーは 1 フレームまたはコンタクトシートに対応し、複数のフレームを書き出す場合は `builtin/imageSequence` のような連番用のマルチプレクサーが必要です。静止画には書き出しプリセットは使えません。`--preset`、`--preset-file`、プロジェクトの既定のプリセット、音声のオプションは動画にだけ適用されます。複数のフレームは 1 枚ずつ書き出すため、途中のフレームで失敗したり書き出しをキャンセルしたりしても、それまでに書き出したファイルは残ります。1 枚の画像は完成してから書き出すため、キャンセルすると何も残りません。MCP の `render_frames` と `contact_sheet` ツール、`@celesta.studio/exporter` の `exportStills` は、動画の書き出しと同じく `muxer` と `videoEncoder`（`{ "id": "builtin/webp", "options": { "lossless": true } }`）を受け取ります。`depth` のような選択式の設定は、文字列（`"16"`）で指定します。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="指定したフレームを書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --frames 0,90 first-scene.tsx check.png
```

```sh title="コンタクトシートを書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --every 30 --contact-sheet --columns 4 --tile-width 320 first-scene.tsx sheet.png
```

```sh title="JPEG のサムネイルを書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --frame 90 --quality 85 first-scene.tsx thumbnail.jpg
```

```sh title="背景が透明な PNG を書き出す"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --frame 90 --video-option transparent=true first-scene.tsx overlay.png
```

:::
:::tab[Windows]

```sh title="指定したフレームを書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --frames 0,90 first-scene.tsx check.png
```

```sh title="コンタクトシートを書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --every 30 --contact-sheet --columns 4 --tile-width 320 first-scene.tsx sheet.png
```

```sh title="JPEG のサムネイルを書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --frame 90 --quality 85 first-scene.tsx thumbnail.jpg
```

```sh title="背景が透明な PNG を書き出す"
& "C:\path\to\Celesta\Celesta-export.exe" --react --frame 90 --video-option transparent=true first-scene.tsx overlay.png
```

:::
::::

`--debug-guides` を加えると、React コンポジションの `<DebugOverlay>` と `<DebugBounds>` を、プレビューと同じように静止画やコンタクトシートに描きます。動画の書き出しには描かれません。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="コンタクトシートでセーフエリアを確かめる"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --every 30 --contact-sheet --debug-guides first-scene.tsx sheet.png
```

:::
:::tab[Windows]

```sh title="コンタクトシートでセーフエリアを確かめる"
& "C:\path\to\Celesta\Celesta-export.exe" --react --every 30 --contact-sheet --debug-guides first-scene.tsx sheet.png
```

:::
::::

## 点滅・コントラスト・テンポを確かめる

どの書き出しも、`--info` も、評価したレイヤーから読み取れる問題を追加の手間なく警告します。1 秒より短いシーン（最も外側の `<Composition chapters>` の項目、または JSON プロジェクトの映像トラックのアイテム）、ベタ塗りの長方形しか映っていないフレーム 0（フレーム 0 はサムネイルであり動画の最初のフレームです）、背後にあるベタ塗りの長方形と色が近すぎるテキストです。どの警告も `warning: short_scene: chapter "intro" lasts 0.50 s …` のように、安定したコードで始まります。

`--check-quality` は全フレーム（または `--from`/`--to` の範囲）を描画してピクセルを測り、ファイルは書き出しません。動画を描画するのと同じくらいの時間がかかり、何か見つかると終了コード 1 で終わります。

| コード | 意味 |
| --- | --- |
| `flashing` | 1 秒間に 3 回を超える点滅（明るさが 10% 以上逆向きに変わる組で、暗い側が 80% 未満）が、画面の縦横 3 分の 1 の範囲のどこかで、その 4 分の 1 を超える面積に起きています。発作を防ぐための WCAG 2.3.1 の一般閃光のしきい値です。警告はフレームと領域を示します。 |
| `red_flashing` | 彩度の高い赤について同じことが起きています（WCAG の赤色閃光のしきい値）。 |
| `low_contrast_text` | テキストと、その背後に描かれたもののコントラストが 4.5:1 未満です（短辺 1080 ピクセルで 24 px 以上、太字なら 18.66 px 以上の大きな文字は 3:1）。1 秒に 2 回ほど、文字のピクセルで測ります。縁取り、影、光彩はテキストの背景として扱われます。フェードインや拡大の途中のテキストは、止まってから測ります。 |
| `short_shot` | ハードカットとハードカットの間の映像が 1 秒未満です。 |
| `short_scene` | チャプターや映像アイテムが 1 秒未満です（上のとおりレイヤーから判定）。 |
| `blank_first_frame` | フレーム 0 が一色です。 |

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="コンポジションを確かめる"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --check-quality first-scene.tsx
```

:::
:::tab[Windows]

```sh title="コンポジションを確かめる"
& "C:\path\to\Celesta\Celesta-export.exe" --react --check-quality first-scene.tsx
```

:::
::::

`--json` を付けると、結果の `warnings` にすべての警告が並び、`quality` にその詳細が入ります。`code`、`message`、測り方の `measured`（`layers` または `pixels`）、`frames`（`from`、終端を含まない `to`、秒単位の `start`/`end`）、さらに該当するときはレイヤーの `layer`、キャンバス上の `region`、測った値の `value`、基準の `limit` です。MCP サーバの `check_quality` ツールも同じチェックを行い、`inspect` ツールは評価したフレームについてレイヤーからのチェックを報告します。これらのチェックは補助であり、認証ではありません。点滅を含む映像は、公開する前に専用の光過敏性解析ツールでも確かめてください。

## 描画に使う API を選ぶ

アプリとエクスポーターの両方で、`--driver` に `auto`（既定）、`vulkan`、`dx12`（Windows）、`metal`（macOS）、`gl` を指定できます。`auto` は wgpu の順序（Vulkan、Metal、DX12、OpenGL）で利用可能な描画アダプタを探します。明示した API は、そのビルドと実行環境の両方で利用できる必要があります。これは描画用 API の選択で、エンコードは引き続きメディアコンポーネントで行います。

::::tabs[書き出しを行う OS]{default="macOS"}
:::tab[macOS]

```sh title="描画 API を指定する"
"/Applications/Celesta.app/Contents/MacOS/Celesta-export" --react --driver auto first-scene.tsx output.mp4
```

:::
:::tab[Windows]

```sh title="描画 API を指定する"
& "C:\path\to\Celesta\Celesta-export.exe" --react --driver auto first-scene.tsx output.mp4
```

:::
::::

スクリプトや AI エージェント向けには `--json` を追加します。進捗は表示されず、完了時に JSON を 1 行だけ出力します。状態、生成ファイル、警告、読み込み後のサイズ・fps・フレーム数、失敗時のエラーコードとメッセージが含まれます。生成ファイルのうち動画には `"muxer"`（`"ffmpeg/mp4"` など）、`"video"` と `"audio"`（エンコーダーの `"component"` と書き出したコーデック文字列の `"codec"`、たとえば `"avc1.64001F"`。音声のない動画では `"audio"` は `null`）、`"alpha"`（`true` または `false`）、マルチプレクサーが書いたすべてのファイルの `"files"` が付きます。音声のある動画には `"loudness"`（`"integratedLufs"`、`"truePeakDbtp"`、`--loudness` を付けたときは掛けたゲインの `"gainDb"`）も付きます。コンポーネントに関するエラーコードは、`unsupported_output`（出力の拡張子を書けるマルチプレクサーがない）、`component_unavailable`（コンポーネントがインストールされていないか、ここでは使えない。理由付き）、`incompatible_components`（マルチプレクサーがエンコーダーのコーデックを受け付けない）、`invalid_option`（エンコーダーにない設定や受け付けない値）、`unknown_preset`（その名前のプリセットがどのプリセットファイルにも組み込みにもない）、`invalid_presets`（プリセットファイルを読めないか、プリセットファイルではない）です。引数が拒否された場合は、状態とエラーのみです。

スクリプトが対応したい警告は `"codedWarnings"` にも入ります。各項目は安定したコード `"code"` と `"message"` を持ちます（該当がなければキーはありません）。`nondeterministic_render` は、コンポジションが描画中に `Math.random()` や、現在時刻を取得する `Date.now()` などの関数を呼び出したことを表します（[アニメーション](/ja/docs/animation/)を参照）。`rough_scenes` は、書き出した範囲にラフカットのシーン（`<Composition chapters>` で `status: 'rough'` のもの。[シーン・キュー・拍](/ja/docs/motion-toolkit/)を参照）があり、仮のカードのまま動画に入ったことを表します。代わりに書き出しを止めるには `--final` を付けます。このとき何も書き出さず、エラーコード `rough_scenes` で失敗します。MCP の `export_video` ツールと `@celesta.studio/exporter` も `final` を受け付け、`codedWarnings` を返します。

描画を初期化すると、テキスト出力の `graphics:` 行に、実際に選ばれたバックエンドとアダプタ名、ソフトウェア描画かハードウェア描画かが表示されます。最終的な `--json` の結果では、同じ情報が `graphics` に入ります（例：`{"backend":"vulkan","adapter":"llvmpipe","software":true}`）。`--info` など、描画を初期化しないコマンドでは省略されます。

CLI の `--json` と MCP の `export_video` のどちらでも、`outputs` の字幕項目の `lang` は、出力パスに `{lang}` がなくても、前後の空白を取り除いた小文字のタグになります（例：`ja-JP` は `ja-jp`）。タグが未指定、空、または `und` のときは `lang` を省略しますが、ファイル名の `{lang}` には `und` が入ります。

ソースビルドを使う場合は、[開発者向け手順](/ja/docs/build-from-source/)に対応する Cargo コマンドがあります。

コマンドラインでの書き出しオプションは、`celesta-exporter --help`（デスクトップ版では `Celesta-export --help`）で確認できます。`celesta-react-render` は Celesta が React コンポジションを評価するための補助コマンドで、`celesta-mcp` は標準入出力を通じて MCP クライアントと通信するサーバです。どちらも `--help` と `--version` ではプロトコル通信を開始しません。React の補助コマンドでこれらのオプションを使えるのは npm パッケージの `celesta-react-render` ラッパーだけです。デスクトップアプリが直接起動する内部用の `dist/cli.js` では使えません。

時刻は秒数、`MM:SS.mmm`、`HH:MM:SS.mmm` の形式で指定できます。指定した範囲は、先頭を `00:00` とする新しい動画として書き出されます。

## GPU がない Linux

Linux で Vulkan を使う場合は `--driver vulkan` を指定します。CI やクラウドのコンテナなど GPU のない環境では、CPU で描画する Mesa のソフトウェア Vulkan ドライバ（lavapipe）をインストールしてください。[ソースからビルドしたツール](/ja/docs/build-from-source/)でも使えます。

```sh title="ソフトウェア Vulkan をインストール"
sudo apt-get install -y mesa-vulkan-drivers
```

「No suitable graphics adapter found」と表示された場合は、ヒントに Mesa/lavapipe の設定方法が表示されます。`VK_DRIVER_FILES` または `VK_ICD_FILENAMES` を設定している場合は、インストール済みの Vulkan ドライバのマニフェストを指していることを確認してください。

ソフトウェア描画は GPU より遅く、4 コアでは 1080p をシーンによって約 10〜60 fps で描画します。全体の前に PNG で 1 フレーム確認してください。リポジトリのルートで実行します。

```sh title="1 フレームを書き出し"
cargo run -p celesta-exporter --release -- --react --driver vulkan packages/cli/examples/title.tsx --frame 0 frame.png
```

最小構成のコンテナにはフォントがないことがあり、少なくとも 1 つなければテキストは描けません。`fonts-dejavu-core`（日本語には `fonts-noto-cjk`）などをインストールするか、`<Font>` でファイルを読み込んでください。

ソフトウェア描画では、RGB から YUV への変換はエンコーダーが行います。そのほうが描画側で変換するより速いためです。`--render-quality draft` はタイミング確認には速いですが、ピクセル確認には不向きです。自分で Celesta をビルドせずコンテナから書き出すには、ルートで [Linux コンテナイメージ](https://github.com/celesta-studio/Celesta/tree/main/packaging/linux)を作り、`/work` にマウントするプロジェクトのフォルダから実行します。`--user` で出力の所有者を root ではなく自分にします。

```sh title="コンテナイメージをビルド"
docker build -f packaging/linux/Dockerfile -t celesta-exporter .
```

```sh title="コンテナで書き出し"
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/work" celesta-exporter export --react first-scene.tsx output.mov
```

イメージには ProRes/MOV と WebM 用の標準 `ffmpeg` プラグインと、H.264/MP4 用の独立した GPL の `ffmpeg-x264` プラグインが同梱されています。コーデックのダウンロードやマウントは不要です。

```sh title="コンテナで MP4 を書き出し"
docker run --rm --user "$(id -u):$(id -g)" -v "$PWD:/work" celesta-exporter export --react first-scene.tsx output.mp4
```

イメージ名の後に `doctor`、`init`、`plugin` を指定すれば、エントリポイントを上書きせずにそのコマンドを実行できます。`export` を省略した従来の書き出しコマンドも引き続き使えます。

> [!NOTE]
> **書き出しの前に**
> MP4 は H.264 映像と AAC 音声です。MOV と WebM については「透過動画」を参照してください。幅・高さは 0 でない偶数にしてください。書き出し中は、参照しているすべてのローカルメディアファイルを利用可能な状態にしておいてください。
