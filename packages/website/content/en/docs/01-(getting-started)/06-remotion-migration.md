If you already make videos with Remotion, keep your React components and frame-based thinking. In Celesta, React describes video layers, not a browser page: rewrite the JSX that draws the scene, but start by keeping the math and data that drive it.

## Make a title card

[Create a Celesta project](/en/docs/create-project/) and save this as `first-scene.tsx` next to the starter `film.tsx`. The background lasts five seconds. At frame 15 the title appears in the timeline and starts fading in on its own clock.

```tsx file=examples/remotion-migration.tsx title="first-scene.tsx"
```

Open `first-scene.tsx` with **File → Open…** in Celesta and press **Space**. Scrub to composition frame 15: `Title` sees frame 0 there. At composition frame 45 it sees frame 30 and the title is fully opaque. Now change the text and save to see the preview reload.

On macOS or Windows, export from the app or run the packaged exporter (use `Celesta-export.exe` on Windows). On Linux, use `celesta-exporter`.

```sh
Celesta-export --react first-scene.tsx first-scene.mp4
```

For the app's full project-to-MP4 walkthrough, see [Make your first video](https://github.com/celesta-studio/Celesta/blob/402ccb615716834936dfa159b46a9e30048a05e9/packages/website/content/en/docs/01-%28getting-started%29/05-first-video.md). For output options and codec requirements, see [Export](/en/docs/export/).

## Remotion → Celesta concepts

Unless noted, import the Celesta APIs from `@celesta.studio/react`.

| In Remotion | In Celesta | What to change |
| --- | --- | --- |
| `registerRoot()` and `<Composition component={…}>` | Default-export a component that returns a root `<Composition>` | Put the scene inside it as children. Keep `width`, `height`, `fps` and `durationInFrames`. If you return multiple compositions, give each a distinct `id`; select one with `--composition <id>`. |
| `useCurrentFrame()` / `useVideoConfig()` | Same hook names | Call inside the composition. Inside a `Sequence`, the clock is local and `durationInFrames` is the sequence's duration. |
| `interpolate()` | `interpolate()` | Map a frame or another number between ranges. Set `extrapolateRight: 'clamp'` to hold the last value rather than extending the curve. |
| `spring({ frame, fps, config })` | `spring({ frame, fps, config })` | Use it for a spring response, but compare timing and overshoot by scrubbing; a matching call isn't a promise of matching motion. |
| `<Sequence from={…} durationInFrames={…}>` | `<Sequence from={…} durationInFrames={…}>` | Children mount only inside the window, with frame 0 at its start. It doesn't create an HTML layout wrapper. |
| `staticFile('logo.png')` | A path in a media component's `src` | For example, use `<Image src="./assets/logo.png" />`. Relative file paths start at the composition entry file, not a served `public/` directory. |
| `<Img>`, video and audio components | `<Image>`, `<Video>`, `<Audio>` | Check [Media](/en/docs/media/) before porting your props. In Celesta, `startFrom` is a time in **seconds** into the asset. |
| Remotion Studio / `npx remotion render` | Desktop preview / `Celesta-export --react` | Open the entry `.tsx` directly; export with the entry and output paths as above. |

## What happens to HTML and CSS?

Celesta doesn't render a DOM tree or interpret CSS. A lowercase `<div>` is rejected as an unsupported element. Replace markup and styles with the drawing features below; these are ways to recreate an effect, not CSS compatibility.

| HTML/CSS in the old scene | Support in Celesta |
| --- | --- |
| `<div>`, `<span>`, stylesheets, CSS classes, Tailwind | No DOM or CSS cascade. Use `Group` to transform layers together, `Rect` for a box, and `Text` for lettering. `Text.style` is Celesta's own text style, not a CSS declaration. |
| `AbsoluteFill`, absolute position, `z-index` | For a full-frame backdrop, size a `Rect` to the composition. Position layers with `x`/`y` and anchors. Later siblings draw on top of earlier ones. |
| Flexbox or CSS Grid | No CSS layout engine. Try `Stack`, `Grid`, or `Center` from `@celesta.studio/layout`, or compute positions yourself. |
| Background colors, borders, gradients, and `border-radius` | Use `Rect` with `fill`, `stroke`, `strokeWidth`, and `cornerRadius`. Use a gradient paint object, not a CSS gradient string. |
| `transform`, `opacity`, transitions, and `@keyframes` | Set layer props such as `x`, `y`, `rotation`, `scale`, and `opacity`. Calculate changes from the frame with `interpolate()` or `spring()`; CSS animation rules don't run. |
| `overflow: hidden`, masks, and CSS filters | Translate to a `Group` with a rectangular `clip`, a `Mask` passed to a group's `mask` prop, or explicit layer effects like `blur` and `shadow`. CSS values aren't parsed. |
| Inline `<svg>` or embedded web widgets | No inline SVG DOM or web widgets. Rebuild vector artwork with layers such as `Path` or use a pre-rendered PNG via `Image`. |

See [Layout & effects](/en/docs/layout/) and [Text & fonts](/en/docs/text-fonts/) for the supported props.

## What VERSUS measured

The [VERSUS benchmark notes](https://github.com/celesta-studio/Celesta/tree/927f1956d8028c59bc3176299cf4e6e247a78b97/examples/versus#readme) compare implementations of one motion graphic, **NEBULA**, using the same math and fonts: 1920 × 1080, 60 fps, 600 frames, no audio. These are historical medians of three runs on Windows 11 with a Core i7-13700F, RTX 4070, and 128 GB RAM. The MP4 measurement is cold CLI start to exit (H.264/libx264, medium, CRF 18; Remotion default GL and concurrency). The edit measurement changes one source color and renders frame 300 to PNG from the CLI.

| Tool in that benchmark | Export 600 frames to MP4 | One color edit → frame 300 as PNG |
| --- | ---: | ---: |
| Remotion 4.0.532 | 46.1 s | 3.4 s |
| Celesta (batch recorded in `7b4ef96`) | 17.6 s | 1.5 s |

Celesta's exact binary revision wasn't recorded; the batch predates subsequent renderer changes. These results describe that scene and setup, not current versions or what to expect from your project.

Before moving an existing project, have your team check [Remotion's official licensing page](https://www.remotion.dev/docs/license) for the terms that apply to your use and review the licenses of any assets or dependencies you plan to carry over.
