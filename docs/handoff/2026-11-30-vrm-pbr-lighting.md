# VRM metallic–roughness lighting

Plain glTF materials in VRM 1.0 avatars respond to the same directional and
ambient lights as MToon. MToon still takes precedence over
`KHR_materials_unlit`; explicit unlit and the unlit white fallback for
primitives with no material are unchanged.

The VRM plugin supplies one shared PBR shader per model, alongside MToon
when needed. It uses a GGX Cook–Torrance specular term and Lambert diffuse
with Schlick Fresnel, plus a hemispherical approximation of environment
reflections driven by the scene's ambient light. Base color and emissive
textures are sRGB; metallic (B), roughness (G), occlusion (R), and normal
textures are linear. PBR slots keep their individual texture transforms
and sample the renderer's existing `TEXCOORD_0`. PBR normal maps honor
authored tangents when present, or use MikkTSpace in glTF UV coordinates
if only normals are present. PBR primitives without normals derive flat
normals and normal-map axes from the final positions and UVs in the shader,
keeping shared vertices and morph streams compact. Celesta handles sidedness and
opaque, mask, and blend modes; glass uses alpha blending, not refraction
or glTF transmission. The shader has no time-dependent state; VRM color,
emission and base UV expression binds are packed from the original
material and the current frame's weights.

## Checks

- `cargo test --locked --manifest-path plugins/Cargo.toml -p celesta-plugin-vrm`
  with lavapipe, `CELESTA_REQUIRE_GPU=1`, and the official sample files
  installed as described in the plugin README. The render tests compare
  unlit-by-the-scene, ambient-only, and directionally lit pixels on metal
  and blended glass, check opacity, and render the lit frame again after
  requesting other frames.
- `cargo build --locked --manifest-path plugins/Cargo.toml -p celesta-plugin-vrm`,
  `cargo clippy --locked --manifest-path plugins/Cargo.toml -p celesta-plugin-vrm --all-targets -- -D warnings`,
  and `cargo fmt --manifest-path plugins/Cargo.toml --all -- --check`.
- Before and after: render the official Seed-san avatar in the same rest
  pose, `1280×720` at `t=1`, with `render-bench` on lavapipe
  (`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json`,
  `XDG_RUNTIME_DIR=/tmp`). The full view uses the reference camera and
  lights. The matching rear detail shows the metal housing and glass
  with the same explicit camera and lights on both revisions. A control
  render of the same avatar with only MToon and explicit unlit materials
  has byte-identical PNGs before and after.
