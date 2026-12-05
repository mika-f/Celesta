::::accordion[トラブルシューティング]{multiple}
:::toggle[同梱ランタイムが見つからない]{open}

macOS ではアプリ全体を Applications にコピーしてから起動します。Windows のポータブル版はアーカイブ全体を展開し、`runtime` と DLL を `Celesta.exe` と同じフォルダに置いてください。不足しているファイルがある場合は、再展開または再インストールしてください。

:::
:::toggle[ソースビルドで FFmpeg が見つからない]

実行ファイルだけでなく、8.1.x の開発ライブラリがインストールされているか確認します。macOS ではメディアプラグインをビルドするシェルで `PKG_CONFIG_PATH` を設定します。Windows は `VCPKG_ROOT` と MSVC ビルドツールを確認し、Linux は `PKG_CONFIG_PATH` に `/opt/ffmpeg8-standard/lib/pkgconfig` などのビルド済み FFmpeg を指定します。[ソースビルドの準備](/ja/docs/build-from-source/)をご覧ください。

:::
:::toggle[動画や音声が表示されない、書き出しが unsupported_output や no_decoder で失敗する]

Celesta は動画と音声をメディアプラグインで読み書きします。プラグインがないと、Problems タブに **No media decoder can run** と表示されます。パッケージ版では、Celesta に同梱のプラグインフォルダ（Windows では `Celesta.exe` と同じフォルダにある `plugins\ffmpeg`、macOS アプリでは `Contents/Resources/PlugIns/ffmpeg`）に `ffmpeg` プラグインが残っているか確認するか、パッケージを再インストールしてください。ソースビルドでは、リポジトリのルートで `node scripts/plugins/build.mts plugins/ffmpeg` を実行し、Celesta を実行するシェルで `CELESTA_PLUGIN_PATH` に `plugins/dist` の絶対パスを設定します（`export CELESTA_PLUGIN_PATH="$PWD/plugins/dist"`）。古いチェックアウトからビルドした `plugins/dist/ffmpeg` は、`celesta-plugin.json` に `"roles": ["codec"]` が含まれている場合があり、Celesta はそれを無視するため、ビルドし直してください。メディアプラグインがないと、動画の書き出しはその拡張子を書き出せるマルチプレクサーがないため `unsupported_output` で失敗し、ヒントにプラグインのインストール方法が案内されます。静止画の書き出しは、動画や音声のファイルを読み込むときに `no_decoder` で失敗します。プラグインの FFmpeg ビルドに動画に必要なエンコーダーがない場合、またはオプションのエンコーダープラグインがない場合（H.264 は同梱のプラットフォームエンコーダーが利用できない場合に `ffmpeg-x264` が必要）、書き出しは `component_unavailable` で理由とともに失敗します。`Celesta-export --list-components --check` を実行すると、どのコンポーネントが使えるかを確認できます。インストール済みでも許可していない `ffmpeg-x264` は読み飛ばされるため、そのエンコーダーは未インストール扱いになります。Plugins タブか `--allow-plugin ffmpeg-x264` で許可してください。`cargo install` でインストールした `celesta-codec-ffmpeg-x264` が `--manifest` の検査に失敗した場合は、代わりに `skipped at discovery (…)` とプログラム自身の理由（libx264 のない FFmpeg でビルドされている、など）が表示されます。プラットフォームの H.264 エンコーダーが見つかっても利用できない場合は、追加プラグインをインストールして `ffmpeg-x264/libx264` を選ぶか、`.mov` にして標準プラグインの ProRes を使ってください。コンポーネントがインストールされていない場合は、コマンドラインでも書き出しページでも、エラーのヒントにインストール済みコンポーネントの一覧表示方法と、承認待ちのプラグインを許可する方法が案内されます。[メディアプラグイン](/ja/docs/plugins/#メディアプラグイン)をご覧ください。

書き出しが `unsupported_media` で失敗したときは、デコーダーは見つかったものの、どれもそのファイルを読めませんでした。MP4 や WAV のような `ffmpeg` プラグインが読める形式に変換するか、そのファイルを読めるデコーダーを持つプラグインをインストールしてください。

:::
:::toggle[メディアが見つからない]

ローカルファイルのパスはコンポジションのファイルを基準に確認し、プロジェクトを共有するときは素材も一緒に渡してください。HTTP(S) の素材は初回に通信が必要です。ネイティブの描画では URL ごとにキャッシュし、更新確認は行わないため、素材を更新したら URL を変えるかキャッシュを削除します。ブラウザでは CORS によるアクセス許可も必要です。

:::
:::toggle[保存してもプレビューが変わらない]

React コンポジションは自動で再読み込みされます。**File → Reload** で再読み込みし、Celesta で開いているファイルを保存したか確認してください。アプリ内ではソースファイルを編集しません。

:::
:::toggle[フォントが違う]

`fontFamily` は描画するコンピューターのインストール済みフォント、または `<Font>` で読み込んだファイルのファミリー名と一致する必要があります。一致しないと別のフォントに切り替わり、警告が出ます。アプリはプレビューの警告にファミリー名を表示し、`celesta-exporter` はファミリー名・ウェイト・テキストレイヤーを含む警告を出力します。OS のフォント管理ツールで正確な名前を確認してください。すべての書き出し環境にフォントをインストールする手間を省くには、エントリファイルと同じフォルダにフォントファイルを置き、`<Font>` で読み込みます。

:::
:::toggle[nondeterministic_render という警告が出る]

コンポジションが、フレームの描画中に `Math.random()`、`Date.now()`、`performance.now()`、`new Date()` のいずれかを呼んでいます。Celesta はこれらをフレームに合わせる（フレームごとに `Math.random()` のシードを決め直し、時計はそのフレームの時刻を返す）ので、動画は何度描いても同じになりますが、値は通常の呼び出しとは異なります。「ランダム」な数は毎フレーム変わり、日付は 1970-01-01 にフレームの時刻を足したものになります。[`@celesta.studio/math`](/ja/docs/math/) のシード付き `random` と `noise` をインデックスをシードにして使い、時間には `useCurrentFrame()` か `useCurrentTime()` を使ってください。実際の現在日時は `prepare()` で取得します。[アニメーション](/ja/docs/animation/)も参照してください。

:::
:::toggle[口が動かない]

リップシンクには非圧縮 WAV 音声と、母音を読み取れるかな・ローマ字の文字起こしが必要です。`prepare()` 内で `loadLipSync()` を実行していること、取得したトラックを `lipSync` に渡していること、そして各口のパスが PSD のレイヤー名と完全に一致していることの 3 点を確認してください。PSD が何も表示されない場合は、PSDTool のプリセットから `layers` を指定します。

:::
:::toggle[エディタが @celesta.studio/react などの Celesta パッケージを解決できない]

Celesta でコンポジションを開き、**File → Set Up TypeScript** を選びます。`tsconfig.json` が `./.celesta/tsconfig.json` を継承しているか確認します。ソースビルドの場合はランタイムのインストール・型生成・ビルドも済ませてください。

`.celesta/` がコンポジションのあるフォルダより上にある場合（コンポジションが `src/` にあり `.celesta/` がプロジェクトのフォルダにある、モノレポでリポジトリのルートにある、など）、そのフォルダをプロジェクトのルートにするには `celesta.config.json` が必要です。**File → Set Up TypeScript in Folder…** でそのフォルダを選ぶと、Celesta は `celesta.config.json` がなければ空のものを置き、`.celesta/` を更新します。

:::
:::toggle[ランタイムの標準出力に書き込まれてコンポジションが失敗する]

Celesta は React コンポジションのランタイムと標準出力を通じてやり取りします。そのため、コンポジションやそれが読み込むパッケージが `process.stdout.write()` で直接書き込むと接続が壊れ、Celesta ランタイム以外が標準出力に書き込んだことを示すエラーで読み込みが止まります。ログには標準エラー出力に出力される `console.log()` や `console.error()` を使ってください。パッケージが自ら標準出力に書き込む場合は、出力を抑えるオプションやログの設定を確認してください。

:::
:::toggle[書き出しが unknown_preset や invalid_presets で失敗する]

`unknown_preset` は、`--preset`（MCP と TypeScript では `preset`）に指定した名前のプリセットが、どのプリセットファイルにもインストール済みメディアプラグイン（`media.presets`）にも見つからないという意味です。Celesta は `--preset-file`、プロジェクトのルートにある `export-presets.json`、`settings.json` と同じフォルダにあるユーザー側のプリセットファイル、インストール済みメディアプラグインが宣言するプリセットの順に探します。名前の大文字と小文字は区別されます。`YouTube 1080p` や `niconico` などの公式プリセットが見つからない場合は、`media.presets` に対応した標準の `ffmpeg` メディアプラグインをインストールまたは更新してください。メッセージが `the default preset … is in no presets file` のときは、プロジェクトのプリセットファイルの `"default"` が、どのファイルにもメディアプラグインにも存在しないプリセットを指しています。名前を修正するか、`"default"` を削除してください。`veryfast` のような名前は x264 のプリセットで、別配布の `ffmpeg-x264/libx264` エンコーダーの設定です。`ffmpeg-x264` をインストールしたうえで、`--video-encoder ffmpeg-x264/libx264 --video-option preset=veryfast` を使います。

`invalid_presets` は、書き出し時に参照する必要のあるプリセットファイルが読み込めない、正しい JSON ではない、または `version` が `1` でないという意味です。エラーメッセージにファイル名が表示されるので、修正するか削除してください。プロジェクトのプリセットが先に見つかり、破損しているのがユーザー側のプリセットファイルだけのときは、同名のプリセットがあるかユーザー側のプリセットファイルを確認できなかった旨の警告を出して書き出しを実行します。`--preset-file` で指定したファイルに同じ問題があるときは、ほかの引数と同様に引数の誤りとして拒否されます。[書き出しプリセット](/ja/docs/export/#書き出しプリセット)をご覧ください。

:::
:::toggle[MP4 の書き出しが始まらない]

サイズは 0 以外の偶数にし、すべてのローカルメディアが利用可能であることを確認してください。出力先ファイルがすでに存在する場合は別のパスを使うか、CLI に `--overwrite` を明示的に指定します。

:::
:::toggle[指定した描画 API を使えない]

`--driver auto` を試すか、OS と GPU が対応している API を選んでください。DX12 は Windows、Metal は macOS 用です。GPU のない Linux では Mesa の lavapipe をインストールして `--driver vulkan` を使います。エラーには、ビルドに含まれていないバックエンドなのか、利用可能な描画アダプタが見つからないのかが表示されます。

:::
::::

## まだ解決しませんか？

OS、再現手順、正確なエラーメッセージを添えて Issue を作成してください。可能なら小さなプロジェクトと、共有できるメディアも添えてください。

[GitHub で問題を報告 ↗](https://github.com/celesta-studio/Celesta/issues)
