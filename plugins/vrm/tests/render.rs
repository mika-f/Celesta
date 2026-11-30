//! The synthetic avatar, still and playing the synthetic clip, drawn by
//! Celesta's GPU renderer, the plugin's provider answering in process: a
//! 1920x1080 layer at density 0.25 (480x270 texels), framed by the `full`
//! camera.
//!
//! It returns early without a GPU adapter, unless `CELESTA_REQUIRE_GPU=1`.

use celesta_composition::{
    AssetLocation, BlendMode, EvaluatedTransform, Layer, LayerContent, Point, Rational,
    ResolvedAsset, Scene, Time,
};
use celesta_gpu_renderer::{Color, GpuFrame, GpuRenderError, GpuRenderOptions, GpuRenderer};
use celesta_plugin_vrm::synthetic::{SyntheticVrm, SyntheticVrma, png};
use celesta_plugin_vrm::{PLUGIN, VrmProvider};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tempfile::TempDir;

/// A 480x270 scene of one plugin layer: the avatar at `path`, 1920x1080
/// layer pixels scaled by 0.25 from the top-left corner, at `time` with
/// `data`.
fn scene(path: &Path, time: f64, data: Value) -> Scene {
    scene_of(&[("model", path)], time, data)
}

/// [`scene`] of the layer's `assets` by name: `model` and its clips.
fn scene_of(assets: &[(&str, &Path)], time: f64, data: Value) -> Scene {
    Scene {
        width: 480,
        height: 270,
        frame_rate: Rational::new(30, 1),
        time: Time::ZERO,
        fonts: Vec::new(),
        layers: vec![Layer {
            id: "avatar".into(),
            transform: EvaluatedTransform {
                anchor: Point { x: 0.0, y: 0.0 },
                scale: Point { x: 0.25, y: 0.25 },
                ..EvaluatedTransform::default()
            },
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            effects: Default::default(),
            content: LayerContent::Plugin {
                plugin: PLUGIN.into(),
                assets: assets
                    .iter()
                    .map(|&(name, path)| {
                        let asset = ResolvedAsset {
                            id: name.into(),
                            location: AssetLocation::File {
                                path: path.to_str().unwrap().into(),
                            },
                        };
                        (name.to_owned(), asset)
                    })
                    .collect(),
                time,
                data,
            },
        }],
        shaders: Vec::new(),
    }
}

/// GPU devices made at once in one process can stall or crash the driver
/// (lavapipe on Linux CI), so the tests draw one at a time.
static GPU: Mutex<()> = Mutex::new(());

fn gpu() -> MutexGuard<'static, ()> {
    GPU.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A renderer onto a transparent background whose plugin layers the VRM
/// provider answers, writing textures to `cache`; `None` without an
/// adapter, unless `CELESTA_REQUIRE_GPU=1`.
fn renderer(cache: &Path) -> Option<GpuRenderer> {
    match GpuRenderer::new(GpuRenderOptions {
        background: Color::rgba(0, 0, 0, 0),
        ..GpuRenderOptions::default()
    }) {
        Ok(renderer) => {
            Some(renderer.with_content_provider(VrmProvider::with_texture_cache(cache)))
        }
        Err(GpuRenderError::RequestAdapter(error)) => {
            assert!(
                std::env::var("CELESTA_REQUIRE_GPU").as_deref() != Ok("1"),
                "GPU tests require an adapter: {error}"
            );
            eprintln!("skipping GPU test because no adapter is available: {error}");
            None
        }
        Err(error) => panic!("could not initialize GPU renderer: {error}"),
    }
}

fn pixel(frame: &GpuFrame, x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * frame.width() + x) * 4) as usize;
    frame.pixels()[offset..offset + 4].try_into().unwrap()
}

#[test]
fn the_avatar_draws_and_repeats() {
    let _gpu = gpu();
    let directory = TempDir::new().unwrap();
    let cache = TempDir::new().unwrap();
    let path = directory.path().join("avatar.vrm");
    std::fs::write(&path, SyntheticVrm::avatar().glb()).unwrap();
    let Some(mut renderer) = renderer(cache.path()) else {
        return;
    };

    let frame = renderer.render(&scene(&path, 1.0, Value::Null)).unwrap();
    assert_eq!((frame.width(), frame.height()), (480, 270));
    // The `full` camera frames the whole avatar, so the canvas's middle is
    // the Body box, opaque; a corner is empty.
    assert_eq!(
        pixel(&frame, 240, 135)[3],
        255,
        "{:?}",
        pixel(&frame, 240, 135)
    );
    assert_eq!(pixel(&frame, 2, 2), [0; 4]);

    let again = renderer.render(&scene(&path, 1.0, Value::Null)).unwrap();
    assert!(
        frame.pixels() == again.pixels(),
        "frame 1.0 drew differently twice"
    );

    // `happy` binds the Body material's base colour to red.
    let happy = renderer
        .render(&scene(&path, 1.0, json!({ "expressions": { "happy": 1 } })))
        .unwrap();
    assert!(frame.pixels() != happy.pixels(), "happy changed no pixel");
}

#[test]
fn pbr_metal_and_blended_dielectric_respond_to_light_without_leaking_between_frames() {
    let _gpu = gpu();
    let directory = TempDir::new().unwrap();
    let cache = TempDir::new().unwrap();
    let Some(mut renderer) = renderer(cache.path()) else {
        return;
    };
    let lit = json!({
        "lights": {
            "directional": [{ "direction": [0, 0, -1], "color": [1, 1, 1], "intensity": 1 }],
            "ambient": [0.1, 0.1, 0.1],
        },
    });
    for (name, metallic, alpha) in [("metal", 1.0, 1.0), ("glass", 0.0, 0.5)] {
        let path = directory.path().join(format!("{name}.vrm"));
        let glb = SyntheticVrm::avatar().glb_with(|root| {
            root["materials"][0] = json!({
                "alphaMode": if alpha < 1.0 { "BLEND" } else { "OPAQUE" },
                "pbrMetallicRoughness": {
                    "baseColorFactor": [0.7, 0.25, 0.1, alpha],
                    "metallicFactor": metallic,
                    "roughnessFactor": 0.5,
                },
            });
            root["meshes"][0]["primitives"][1]["mode"] = json!(1);
        });
        std::fs::write(&path, glb).unwrap();
        let lit_frame = renderer.render(&scene(&path, 1.0, lit.clone())).unwrap();
        let dark_frame = renderer
            .render(&scene(&path, 0.0, json!({ "lights": {} })))
            .unwrap();
        let ambient_frame = renderer
            .render(&scene(
                &path,
                0.5,
                json!({ "lights": { "ambient": [0.1, 0.1, 0.1] } }),
            ))
            .unwrap();
        let lit_pixel = pixel(&lit_frame, 240, 135);
        let dark_pixel = pixel(&dark_frame, 240, 135);
        let ambient_pixel = pixel(&ambient_frame, 240, 135);
        assert_eq!(dark_pixel[..3], [0; 3], "{name}");
        assert!(
            lit_pixel[0] > ambient_pixel[0] && ambient_pixel[0] > 0,
            "{name}: {lit_pixel:?} vs {ambient_pixel:?}"
        );
        assert_eq!(lit_pixel[3], dark_pixel[3], "{name}: light changed opacity");
        if alpha < 1.0 {
            assert!((1..255).contains(&lit_pixel[3]), "{name}: {lit_pixel:?}");
        } else {
            assert_eq!(lit_pixel[3], 255, "{name}");
        }
        let again = renderer.render(&scene(&path, 1.0, lit.clone())).unwrap();
        assert_eq!(lit_frame.pixels(), again.pixels(), "{name} frame changed");
    }
}

#[test]
fn pbr_box_without_normals_shades_flat_after_morphing() {
    let _gpu = gpu();
    let directory = TempDir::new().unwrap();
    let cache = TempDir::new().unwrap();
    let Some(mut renderer) = renderer(cache.path()) else {
        return;
    };
    let path = directory.path().join("box.vrm");
    let glb =
        SyntheticVrm::avatar().glb_with(|root| {
            root["meshes"][0]["primitives"][0]["attributes"]
                .as_object_mut()
                .unwrap()
                .remove("NORMAL");
            root["meshes"][0]["primitives"][1]["mode"] = json!(1);
            root["meshes"][0]["weights"] = json!([0, 0, 0]);
            root["extensions"]["VRMC_vrm"]["expressions"]["preset"]["happy"]["materialColorBinds"] =
                json!([]);
            root["extensions"]["VRMC_vrm"]["expressions"]["preset"]["happy"]["morphTargetBinds"]
                [0]["index"] = json!(1);
            root["materials"][0] = json!({
                "pbrMetallicRoughness": { "metallicFactor": 0, "roughnessFactor": 1 }
            });
        });
    std::fs::write(&path, glb).unwrap();
    let data = json!({
        "camera": { "position": [3, 0.8, 0], "target": [0, 0.8, 0] },
        "lights": { "directional": [
            { "direction": [-0.2, 1, 0], "color": [1, 1, 1], "intensity": 2 }
        ] },
    });
    let rest = renderer.render(&scene(&path, 0.0, data.clone())).unwrap();
    let [top, bottom] = [105, 165].map(|y| pixel(&rest, 240, y));
    assert_eq!(top[3], 255);
    assert_eq!(bottom[3], 255);
    assert!(
        top[0] > 25 && top[0].abs_diff(bottom[0]) <= 2,
        "{top:?} vs {bottom:?}"
    );

    let mut morph = data.clone();
    morph["expressions"] = json!({ "happy": 1 });
    let morphed = renderer.render(&scene(&path, 0.0, morph)).unwrap();
    let before = pixel(&rest, 240, 135);
    let after = pixel(&morphed, 240, 135);
    assert!(after[0] > before[0] + 3, "{before:?} vs {after:?}");
    let repeated = renderer.render(&scene(&path, 0.0, data)).unwrap();
    assert_eq!(rest.pixels(), repeated.pixels());
}

#[test]
fn pbr_flat_normal_map_green_points_down() {
    let _gpu = gpu();
    let directory = TempDir::new().unwrap();
    let cache = TempDir::new().unwrap();
    let Some(mut renderer) = renderer(cache.path()) else {
        return;
    };
    let mut vrm = SyntheticVrm::avatar();
    let image = vrm.images.len();
    vrm.images
        .push(("image/png".into(), png(1, 1, &[[128, 230, 204, 255]])));
    let [smooth, flat] = [false, true].map(|flat| {
        let path = directory.path().join(format!("flat-{flat}.vrm"));
        let glb = vrm.glb_with(|root| {
            root["meshes"][0]["primitives"][0]["mode"] = json!(1);
            root["meshes"][0]["primitives"][1]["mode"] = json!(1);
            root["extensions"]["VRMC_vrm"]["firstPerson"]["meshAnnotations"] = json!([]);
            if flat {
                root["meshes"][1]["primitives"][0]["attributes"]
                    .as_object_mut()
                    .unwrap()
                    .remove("NORMAL");
            }
            let textures = root["textures"].as_array_mut().unwrap();
            let normal = textures.len();
            textures.push(json!({ "source": image }));
            root["materials"][2] = json!({
                "pbrMetallicRoughness": { "metallicFactor": 0, "roughnessFactor": 1 },
                "normalTexture": { "index": normal },
            });
        });
        std::fs::write(&path, glb).unwrap();
        let data = json!({
            "camera": { "position": [0, 1.45, 1], "target": [0, 1.45, 0] },
            "lights": { "directional": [
                { "direction": [0, 1, 0], "color": [1, 1, 1], "intensity": 2 }
            ] },
        });
        let frame = renderer.render(&scene(&path, 0.0, data)).unwrap();
        pixel(&frame, 240, 135)
    });
    assert_eq!(smooth[3], 255, "{smooth:?}");
    assert!(smooth[0] > 25, "{smooth:?}");
    assert!(
        smooth
            .into_iter()
            .zip(flat)
            .all(|(a, b)| a.abs_diff(b) <= 2),
        "{smooth:?} vs {flat:?}"
    );
}

#[test]
fn pbr_textures_use_linear_gb_and_srgb_color() {
    let _gpu = gpu();
    let directory = TempDir::new().unwrap();
    let cache = TempDir::new().unwrap();
    let Some(mut renderer) = renderer(cache.path()) else {
        return;
    };
    let base = [166, 104, 71, 255];
    let packed = [29, 135, 206, 255];
    let emissive = [83, 114, 54, 255];
    let mut vrm = SyntheticVrm::avatar();
    let first = vrm.images.len();
    for pixel in [base, packed, emissive] {
        vrm.images.push(("image/png".into(), png(1, 1, &[pixel])));
    }
    let linear = |value: u8| f32::from(value) / 255.0;
    let rgb = |rgba: [u8; 4]| {
        [rgba[0], rgba[1], rgba[2]].map(|value| ((linear(value) + 0.055) / 1.055).powf(2.4))
    };
    let [r, g, b] = rgb(base);
    let emission = rgb(emissive).map(|channel| channel * 0.25);
    let roughness = linear(packed[1]);
    let metallic = linear(packed[2]);
    let mut render = |name: &str, textured: bool, roughness: f32, metallic: f32| {
        let path = directory.path().join(format!("{name}.vrm"));
        let glb = vrm.glb_with(|root| {
            let material = &mut root["materials"][0];
            *material = json!({
                "pbrMetallicRoughness": {
                    "baseColorFactor": if textured { [1.0; 4] } else { [r, g, b, 1.0] },
                    "metallicFactor": if textured { 1.0 } else { metallic },
                    "roughnessFactor": if textured { 1.0 } else { roughness },
                },
                "emissiveFactor": if textured { [0.25; 3] } else { emission },
            });
            if textured {
                let textures = root["textures"].as_array_mut().unwrap();
                let base = textures.len();
                textures.extend((0..3).map(|i| json!({ "source": first + i })));
                let material = &mut root["materials"][0];
                material["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": base });
                material["pbrMetallicRoughness"]["metallicRoughnessTexture"] =
                    json!({ "index": base + 1 });
                material["emissiveTexture"] = json!({ "index": base + 2 });
            }
            root["meshes"][0]["primitives"][1]["mode"] = json!(1);
        });
        std::fs::write(&path, glb).unwrap();
        let lit = json!({ "lights": {
            "directional": [{ "direction": [0, 0, -1], "color": [1, 1, 1], "intensity": 0.5 }],
            "ambient": [0.2, 0.2, 0.2],
        } });
        [json!({ "lights": {} }), lit].map(|data| {
            let frame = renderer.render(&scene(&path, 0.0, data)).unwrap();
            pixel(&frame, 240, 135)
        })
    };

    let textured = render("textured", true, roughness, metallic);
    let factors = render("factor-equivalent", false, roughness, metallic);
    for (actual, expected) in textured.into_iter().zip(factors) {
        assert_eq!(actual[3], 255);
        assert!(
            actual
                .into_iter()
                .zip(expected)
                .all(|(a, b)| a.abs_diff(b) <= 2),
            "textured {actual:?}, equivalent factors {expected:?}",
        );
    }
    assert_ne!(
        textured[1],
        render("wrong-roughness", false, metallic, metallic)[1]
    );
    assert_ne!(
        textured[1],
        render("wrong-metallic", false, roughness, roughness)[1]
    );
}

#[test]
fn the_avatar_moves() {
    let _gpu = gpu();
    let directory = TempDir::new().unwrap();
    let cache = TempDir::new().unwrap();
    let model = directory.path().join("avatar.vrm");
    std::fs::write(&model, SyntheticVrm::avatar().glb()).unwrap();
    let clip = directory.path().join("clip.vrma");
    std::fs::write(&clip, SyntheticVrma::clip().glb()).unwrap();
    let Some(mut renderer) = renderer(cache.path()) else {
        return;
    };
    let assets = [("model", model.as_path()), ("motion0", clip.as_path())];
    let data = json!({ "motions": [{ "clip": "motion0" }] });

    // Over the clip's second the hips travel 0.5 m toward the camera and
    // `happy` reddens the body.
    let start = renderer
        .render(&scene_of(&assets, 0.0, data.clone()))
        .unwrap();
    let end = renderer
        .render(&scene_of(&assets, 1.0, data.clone()))
        .unwrap();
    assert!(start.pixels() != end.pixels(), "the clip moved no pixel");
    let again = renderer.render(&scene_of(&assets, 1.0, data)).unwrap();
    assert!(
        end.pixels() == again.pixels(),
        "frame 1.0 of the clip drew differently twice"
    );
}
