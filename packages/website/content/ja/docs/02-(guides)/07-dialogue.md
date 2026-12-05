台詞のシーンは 3 つの要素で構成され、React と JSON プロジェクトの両方で使えます。

- **キャラクター**は表情ごとの画像やレイヤー付き PSD の立ち絵、任意の口パク用の口パーツ、字幕の見た目を定義します。
- **キャラクタービュー**は立ち絵を画面に配置します。
- **台詞**は字幕を表示し、音声を再生し、表示中のビューの表情や口を変更できます。

## React で最初の会話を作る

以下のファイルと同じフォルダに、立ち絵 2 枚と音声 2 本を保存します。

```tsx file=examples/dialogue.tsx title="dialogue.tsx"
```

1. **キャラクターを宣言します**：`<Assets>` の内側に `<Character>` を記述します。ref を通じてビューから参照し、`subtitle` には `Text` と同じ位置・スタイル用の props を指定できます。
2. **ビューを配置します**：`<CharacterView>` で立ち絵を配置します。台詞で表情を指定しない間は `defaultExpression` を表示し、他のレイヤーと同様に `x`、`y`、`scale`、アンカーを指定できます。
3. **各台詞のタイミングを指定します**：`<Dialogue>` を `Sequence` で囲みます。字幕・音声・`expression` はそのシーケンスが有効な間だけ適用され、終了するとビューは既定の状態に戻ります。

> [!NOTE]
> **1 つのビューに複数の台詞**
> `Dialogue` はキャラクターではなくビューを指すので、台詞を変えても同じ立ち絵が同じ場所に残ります。2 人の会話には、2 つ目の `Character` とビューを追加します。

`Audio` と同様に、`volume`、`startFrom`、`playbackRate`、`muted` で台詞の音声を調整できます。`Dialogue` に `x`、`y`、`opacity` を指定すると字幕の位置移動やフェードができ、`Transition` の中で使うのに便利です。

`Dialogue` の子要素として `<Span>` を使うと、台詞の一部を強調できます。`subtitle.render` には記述したとおりの台詞が `content` として渡されるため、`<Text style={style}>{content}</Text>` として描画すれば強調が維持されます。`text` には同じ台詞がプレーンな文字列として渡されます。

## 自動リップシンク

`loadLipSync()` は音声を分析し、発話区間に文字起こしの母音を配分して、各時点の口の形（`a`、`i`、`u`、`e`、`o`、`closed`）を生成します。`prepare()` から呼び出し、`Dialogue` または `CharacterView` に `lipSync` として渡します。

```tsx file=examples/lip-sync.tsx title="lip-sync.tsx"
```

- **音声**は非圧縮 WAV が必要です。母音を読めるよう、文字起こしはかなまたはローマ字で書いてください。漢字はスキップされます。
- **字幕と別の発話テキスト**：並べる台詞にかなの `spokenText` を付け（`text: 'HPが1です。'`、`spokenText: 'えいちぴーがいちです。'`）、`prepare()` で `loadDialogueLipSync(lines)` を呼び出します。字幕と字幕ファイルには `text` が表示され、口の動きと音声合成エンジンは `spokenText` に従います。
- **PSD の立ち絵**は `face/mouth/a` のようなパスで口のレイヤーを指定します。立ち絵ファイルは全フォルダが非表示のことが多いので、`layers` にレイヤーパス配列、PSDTool の状態文字列、または `loadPsdPreset()` で読み込んだ `.pfv` のお気に入りを指定して表示レイヤーを選びます。
- **画像の立ち絵**でも口パクできます。`portrait.lipSync` に、形ごとに立ち絵と同じサイズの透明な口画像を指定します。こうすると重ねたときに位置が揃います。
- 手動で口を動かすには、`CharacterView` または `Dialogue` に `mouth="a"`（または別の形）を渡します。`useLipSync(track)` で現在の形を取得し、別の場所で使えます。

## 会話を自動で並べる

`prepare()` で `planDialogue(lines, { fps, gap, sceneLeadIn })` を呼び出すと、各音声ファイルの長さを計測して台詞を順に並べます。`durationInFrames` を指定した台詞は計測されません。`gap` と `leadIn` は秒単位、`durationInFrames` はフレーム単位です。各台詞には `audio` または正の `durationInFrames` が必要です。`Composition` の `durationInFrames` には `plan` から得た長さを設定し、`DialogueSeries` の `views` で話者名と表示先を対応付けます。他の演出のタイミングには、`plan` の `line()`、`startOf()`、`range()`、`scene()` を利用できます。

長い台詞は、音声とリップシンクを 1 本のまま再生し続けながら、字幕だけをページ単位で切り替えて表示できます。台詞の開始からのフレーム数で `subtitlePages`（`{ from, durationInFrames?, text }` の配列。全ページを連結すると台詞の `text` になる）を指定するか、`prepare()` で `paginateSubtitles(lines, { fps, style, maxWidth, maxLines })` を呼んで実際の文字計測に基づいて自動分割します。`emphasis`（書記素クラスタ単位の範囲と色・太さ、または話者の `subtitle.emphasisStyles` に定義した名前）は、どのページに配置されても該当の語句を強調します。`subtitle.render` には現在のページ、その強調情報、台詞全体で共通のクロックが渡されるため、ページが切り替わっても字幕帯の登場アニメーションが最初からやり直されることはありません。

```tsx file=examples/dialogue-series.tsx title="dialogue-series.tsx"
```

`holdThroughGap` を指定すると、台詞の後に続く間（ギャップ）のあいだも、前の台詞の字幕と表情を保持します。`holdSubtitle` を指定すると、カスタムの `subtitle.render` で描画する字幕の背景を台詞と台詞のあいだも維持でき、`held` フラグでそのギャップ中かどうかを判別できます。`subtitle.render` には `text`、`character`（`displayName` を含む）、`metrics`、`style`、`maxWidth`、`frame`、`durationInFrames` が渡されるため、文字サイズに合わせた字幕パネルを描画できます。全体の例はリポジトリの `with-dialogue-series.tsx` を参照してください。

1 つの台詞の途中で表情を切り替えるには、`expression` に単一の表情名の代わりに `{ at, expression }` のキューの配列を渡します。`at` は `lipSync` と同じクロックで、台詞の先頭（音声の最初のサンプル）からの秒数です。最初のキューより前はビュー自身の表情が表示され、各キューの時刻以降はそれぞれのキューで指定した表情に切り替わり、最後の表情が台詞の終わりまで（`holdThroughGap` 有効時は次の台詞までの間を含めて）続きます。キューの `at` は 0 以上で昇順に並べる必要があります。秒数を手で書く代わりに、`timingFromVoicevox(query).pauses[0].start`（読点でのポーズの開始時刻）のように音声データから取得しておくと、音声を再生成してもずれません。他のコンポーネントから同じ表情を参照するには `expressionAt(expression, seconds)` を使います。

```ts
{ id: 'psd-2', speaker: 'kiritan', audio: './voices/psd-2.wav', text: '…',
  expression: [{ at: 0, expression: 'smile' }, { at: timing.pauses[0].start, expression: 'smug' }] }
```

VOICEVOX・AivisSpeech・SHAREVOX で生成した音声には、WAV に文字起こしの母音を配分する代わりに、合成に使った AudioQuery と [@celesta-plugin/voicevox](/ja/docs/voicevox/)・[@celesta-plugin/aivis-speech](/ja/docs/aivis-speech/)・[@celesta-plugin/sharevox](/ja/docs/sharevox/) のいずれかを利用できます。COEIROINK v2 では [@celesta-plugin/coeiroink](/ja/docs/coeiroink/) で合成すると、エンジンが予測したモーラの長さから口を動かします。

台本を VOICEVOX Engine に読み上げさせるには、`planDialogue()` の前に [@celesta-plugin/voicevox](/ja/docs/voicevox/) の `prepareNarration()` を呼び出します。各台詞を合成して音声をキャッシュし、`audio` と `lipSync` を設定するため、発話テキストや声の設定が変わった台詞だけが再合成されます。

## 音声ソフトの書き出しフォルダを読み込む

VOICEROID、A.I.VOICE、AquesTalk 系のソフトでは、台詞ごとに音声 `name.wav` と同じ名前のテキスト `name.txt` を並べて保存できます。`prepare()` で `importVoiceFolder({ directory, speaker })` を呼び出すと、このフォルダを読み込んで `planDialogue()` に渡せる台詞の配列を生成します。ID はファイル名、字幕はテキストファイル、長さは音声データ、リップシンクは波形から作成されます。再生順はどの OS でもファイル名の自然順（`voice-2` の後に `voice-10`）になります。

```tsx
const lines = await importVoiceFolder({ directory: './voices/akane', speaker: 'akane', manifest: './voices/akane/manifest.json' });
plan = await planDialogue(lines, { fps: 30 });
```

テキストは既定で UTF-8 として読み込みますが、`encoding: 'utf-16le'` や `'shift_jis'` も指定できます。デコードできないファイルは文字化けした字幕を表示せず、ファイルパス付きのエラーになります。任意のマニフェスト（`{ "lines": [{ "file": "voice-1", "id", "speaker", "text", "spokenText", "scene", "expression", "gap" }] }`）を渡すと、ID、順番、話者、字幕、かなの発話テキスト、シーン、表情、間（ギャップ）を上書きできます。口の母音はかなの `spokenText`、指定がない場合はテキストから取得します。漢字を含み `spokenText` のない台詞は、警告を出して口の開閉のみを行います。

コンポジションを開いている間に音声やテキストファイルを再保存・追加・削除すると、エントリファイルのフォルダ外にあるファイルであってもプレビューが自動的に再読み込みされ、音声が長くなった場合は後続の台詞のタイミングも連動してずれます。書き込み途中のファイルペアを検出した場合は再読み込みを中止し、保存が完了するまで直前の正常なプレビューを維持します（`incomplete: 'skip'` を指定すると、書き込み途中の台詞を除外して読み込みます）。読み込めるのは非圧縮の PCM または float 形式の WAV のみです。

## 声の大きさをそろえる

話者や音声合成エンジンが異なると、音声の音量レベルに大きな差が出ることがあります。`prepare()` で `planDialogue()` の前に `matchVoiceLevels(lines, { targetRmsDbfs, peakCeilingDbfs, maxBoostDb, maxCutDb, speakers })` を呼び出し、返された `lines` を渡してください。ローカルの PCM/float WAV を 1 回だけ計測し、目標値に近づける一定のゲインを各台詞の `volume`（数値でもキーフレームでもよく、時刻とイージングは保持されます）に掛け合わせます。この関数を呼ばない限り音量は変わりません。

計測対象は、ゲート付きの発話 RMS（dBFS。-60 dBFS 未満の無音と、発話より 20 dB 以上小さい部分を除外してチャンネルごとに計測）と、全チャンネルを通じたサンプルピークです。これは扱いやすい第一歩としての調整であり、LUFS ではなく聴感上の音量一致を保証するものでもありません。ゲインは `maxBoostDb`/`maxCutDb` の範囲にクランプされ、`peakCeilingDbfs` を超えないように抑えられます。無音やごく短い録音には 0 dB が適用されます。話者ごとに `speakers: { name: { offsetDb, targetRmsDbfs } }`、台詞ごとに `voiceLevel`（`false` で無調整、`{ offsetDb }` または `{ targetRmsDbfs }` で調整、`{ gainDb }` で固定ゲイン）を指定できます。`matched.report` には各台詞の計測された音量レベル、適用ゲイン、どの制限値で抑えられたかが記録されます。計測結果はファイル内容ごとにキャッシュされるため、WAV を差し替えると自動的に再計測されます。

誰かが話している間だけ BGM やゲーム音の音量を下げるには、`duck={{ under: 'voice' }}` を指定します。台詞の声は、`duckGroup` で別のグループ（`null` ならグループなし）を指定しない限り `"voice"` グループに属しています。`report` で検出された発話区間だけに合わせたい場合は、代わりに `prepare()` で `duckingVolume(plan, { volume, to }, { levels: report })` から `volume` を生成します。発話区間そのものは `speechIntervals(plan, { levels })` で取得できます。全体の流れは `packages/cli/examples/with-voice-level-matching.tsx` を参照してください。

## 実際の素材で確認

`packages/cli/examples/with-dialogue-series.tsx` は音声の長さに合わせた会話、`packages/cli/examples/with-lip-sync.tsx` は PSD 立ち絵のリップシンク、`packages/cli/examples/with-voice-folder.tsx` は音声フォルダから台本を読み込むサンプルです。[GitHub](https://github.com/celesta-studio/Celesta) の **Code → Download ZIP** からソースを取得し、素材を含むアーカイブ全体を展開して、**File → Open…** からエントリファイルを開いてください。ソースからのビルドは不要です。
