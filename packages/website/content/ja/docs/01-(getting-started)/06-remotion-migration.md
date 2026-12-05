Remotion で動画を作ったことがあるなら、React コンポーネントとフレームを基準にした考え方はそのまま使えます。Celesta で React が記述するのは Web ページではなく、動画のレイヤーです。まずは描画する JSX を置き換え、アニメーションの計算やデータは残しましょう。

## タイトルカードを作る

[Celesta プロジェクトを作成](/ja/docs/create-project/)し、スターターの `film.tsx` と同じ場所に `first-scene.tsx` として保存します。背景は 5 秒間表示されます。タイトルはフレーム 15 から表示され、その時点をフレーム 0 としてフェードインします。

```tsx file=examples/remotion-migration.tsx title="first-scene.tsx"
```

Celesta の **File → Open…** から `first-scene.tsx` を開き、**Space** キーで再生します。コンポジションのフレーム 15 では `Title` のフレームは 0、フレーム 45 では 30 になり、タイトルが完全に表示されます。文字を変えて保存するとプレビューが更新されます。

macOS・Windows ではアプリから書き出すか、同梱の CLI を使います。Windows での実行ファイル名は `Celesta-export.exe`、Linux では `celesta-exporter` です。

```sh
Celesta-export --react first-scene.tsx first-scene.mp4
```

プロジェクト作成から MP4 までアプリの操作を順に確認するなら、[最初の動画を作る](https://github.com/celesta-studio/Celesta/blob/402ccb615716834936dfa159b46a9e30048a05e9/packages/website/content/ja/docs/01-%28getting-started%29/05-first-video.md)を参照してください。出力オプションやコーデックの要件は[書き出し](/ja/docs/export/)にあります。

## Remotion と Celesta の対応表

特に記載がない Celesta の API は `@celesta.studio/react` からインポートします。

| Remotion | Celesta | 書き換えるところ |
| --- | --- | --- |
| `registerRoot()` と `<Composition component={…}>` | ルートに `<Composition>` を返すコンポーネントをデフォルトエクスポート | シーンを子要素として渡します。`width`、`height`、`fps`、`durationInFrames` は引き続き指定します。複数ある場合はそれぞれに異なる `id` を付け、`--composition <id>` で選べます。 |
| `useCurrentFrame()` / `useVideoConfig()` | 同名のフック | コンポジションの内側で呼びます。`Sequence` 内ではフレームがローカルになり、`durationInFrames` はその区間の長さになります。 |
| `interpolate()` | `interpolate()` | フレームなどの数値を別の範囲に写します。終点以降も最後の値を保つなら `extrapolateRight: 'clamp'` を指定します。 |
| `spring({ frame, fps, config })` | `spring({ frame, fps, config })` | バネの動きに使えます。同じ呼び出しでも動きまで一致するとは限らないので、フレームを送ってタイミングや行き過ぎを比べてください。 |
| `<Sequence from={…} durationInFrames={…}>` | `<Sequence from={…} durationInFrames={…}>` | 子要素は指定区間でだけマウントされ、区間の先頭がフレーム 0 です。HTML のレイアウト用ラッパーは生成しません。 |
| `staticFile('logo.png')` | メディアコンポーネントの `src` にパスを指定 | 例は `<Image src="./assets/logo.png" />`。相対パスは配信される `public/` ではなく、コンポジションのエントリーファイルを基準にします。 |
| `<Img>`、動画・音声コンポーネント | `<Image>`、`<Video>`、`<Audio>` | props の移行前に[メディア](/ja/docs/media/)を確認してください。Celesta の `startFrom` は素材の先頭からの時間を**秒**で指定します。 |
| Remotion Studio / `npx remotion render` | デスクトップでプレビュー / `Celesta-export --react` | エントリーの `.tsx` を直接開きます。CLI での書き出しには上の例のように入力と出力のパスを指定します。 |

## HTML・CSS はどう置き換える？

Celesta は DOM を描画せず、CSS も解釈しません。小文字の `<div>` は未対応の要素としてエラーになります。次の表は見た目を作り直すための対応例で、CSS の互換性を示すものではありません。

| 移行元の HTML・CSS | Celesta での対応 |
| --- | --- |
| `<div>`、`<span>`、スタイルシート、CSS クラス、Tailwind | DOM や CSS カスケードはありません。まとめて変形するなら `Group`、四角形なら `Rect`、文字なら `Text` を使います。`Text.style` は Celesta 独自の文字スタイルです。 |
| `AbsoluteFill`、絶対配置、`z-index` | 全画面の背景にはコンポジションと同じ大きさの `Rect` を使います。位置は `x` / `y` とアンカーで指定し、後に書いた兄弟レイヤーが手前に描かれます。 |
| Flexbox、CSS Grid | CSS レイアウトエンジンはありません。`@celesta.studio/layout` の `Stack`、`Grid`、`Center` を使うか、座標を計算します。 |
| 背景色、枠線、グラデーション、`border-radius` | `Rect` の `fill`、`stroke`、`strokeWidth`、`cornerRadius` を使います。グラデーションは CSS 文字列ではなく、塗りのオブジェクトで指定します。 |
| `transform`、`opacity`、トランジション、`@keyframes` | `x`、`y`、`rotation`、`scale`、`opacity` などの props を使います。変化は `interpolate()` や `spring()` でフレームから計算します。CSS アニメーションは動きません。 |
| `overflow: hidden`、マスク、CSS フィルター | 矩形で切り抜くなら `Group` の `clip`、マスクなら `mask` prop に `Mask` を渡します。効果は `blur` や `shadow` などの props で指定します。CSS の値は解釈されません。 |
| インラインの `<svg>`、埋め込み Web ウィジェット | SVG の DOM や Web ウィジェットは描画しません。ベクター図形は `Path` などで描き直すか、書き出した PNG を `Image` で読み込みます。 |

対応する props は[レイアウトとエフェクト](/ja/docs/layout/)と[テキストとフォント](/ja/docs/text-fonts/)を参照してください。

## VERSUS の計測条件

[VERSUS の計測記録](https://github.com/celesta-studio/Celesta/tree/927f1956d8028c59bc3176299cf4e6e247a78b97/examples/versus#readme)では、同じ計算式とフォントを使ったモーショングラフィックス **NEBULA**（1920 × 1080、60 fps、600 フレーム、音声なし）を比較しています。下の値は Windows 11、Core i7-13700F、RTX 4070、RAM 128 GB で各 3 回計測した当時の中央値です。MP4 は CLI のコールド起動から終了までを計測しました（H.264/libx264、medium、CRF 18、Remotion の GL と並列数は既定値）。編集の計測ではソースの色を 1 か所変え、CLI でフレーム 300 を PNG に書き出しています。

| 計測に使ったツール | 600 フレームを MP4 に書き出し | 1 色変更 → フレーム 300 を PNG に書き出し |
| --- | ---: | ---: |
| Remotion 4.0.532 | 46.1 秒 | 3.4 秒 |
| Celesta（`7b4ef96` に記録された計測） | 17.6 秒 | 1.5 秒 |

Celesta のバイナリの正確なリビジョンは記録されておらず、計測後にもレンダラーは変更されています。現行版や別のプロジェクトにそのまま当てはまる数字ではありません。

既存プロジェクトを移す前に、利用形態に適用される条件を担当者が [Remotion 公式のライセンスページ](https://www.remotion.dev/docs/license)で確認し、引き継ぐ素材や依存関係のライセンスも個別に確認してください。
