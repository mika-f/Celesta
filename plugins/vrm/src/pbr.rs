use celesta_plugin::{CustomMaterial, SceneShader, ShaderTexture, TextureRef};
use std::mem::size_of;

use crate::mtoon::{MtoonOverrides, texture_rows};

#[derive(Debug)]
pub(crate) struct Pbr {
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub normal_scale: f32,
    pub occlusion_strength: f32,
    pub emissive: [f32; 3],
    pub base_texture: Option<TextureRef>,
    pub metallic_roughness_texture: Option<TextureRef>,
    pub normal_texture: Option<TextureRef>,
    pub occlusion_texture: Option<TextureRef>,
    pub emissive_texture: Option<TextureRef>,
}

const SLOTS: [&str; 5] = [
    "base color",
    "metallic roughness",
    "normal",
    "occlusion",
    "emissive",
];
const FLAT_NORMALS_OFFSET: usize = 11 * size_of::<f32>();

pub(crate) fn use_flat_normals(params: &mut [u8]) {
    params[FLAT_NORMALS_OFFSET..FLAT_NORMALS_OFFSET + size_of::<f32>()]
        .copy_from_slice(&1.0_f32.to_le_bytes());
}

pub(crate) fn shader() -> SceneShader {
    SceneShader {
        name: Some("glTF PBR".into()),
        wgsl: include_str!("pbr.wgsl").into(),
        textures: SLOTS
            .into_iter()
            .map(|name| ShaderTexture {
                name: Some(name.into()),
                empty: Default::default(),
            })
            .collect(),
    }
}

impl Pbr {
    fn slots(&self) -> [Option<&TextureRef>; SLOTS.len()] {
        [
            self.base_texture.as_ref(),
            self.metallic_roughness_texture.as_ref(),
            self.normal_texture.as_ref(),
            self.occlusion_texture.as_ref(),
            self.emissive_texture.as_ref(),
        ]
    }

    pub(crate) fn custom_material(&self, shader: usize) -> CustomMaterial {
        CustomMaterial {
            shader,
            params: self.params(&MtoonOverrides::default()),
            textures: self
                .slots()
                .into_iter()
                .map(|slot| slot.map(|slot| slot.texture))
                .collect(),
            outline: None,
            requires_tangents: false,
        }
    }

    pub(crate) fn has_binds(&self, binds: &MtoonOverrides) -> bool {
        binds.base_color.is_some()
            || binds.emission_color.is_some()
            || binds.texture_offset.is_some()
            || binds.texture_scale.is_some()
    }

    pub(crate) fn params(&self, binds: &MtoonOverrides) -> Vec<u8> {
        let default = MtoonOverrides::default();
        let [r, g, b] = binds.emission_color.unwrap_or(self.emissive);
        let mut rows = [[0.0; 4]; 3 + 2 * SLOTS.len()];
        rows[0] = binds.base_color.unwrap_or(self.base_color);
        rows[1] = [
            self.metallic,
            self.roughness,
            self.normal_texture
                .as_ref()
                .map_or(0.0, |_| self.normal_scale),
            self.occlusion_strength,
        ];
        rows[2] = [r, g, b, 0.0];
        for (index, (slot, pair)) in self
            .slots()
            .into_iter()
            .zip(rows[3..].as_chunks_mut::<2>().0.iter_mut())
            .enumerate()
        {
            let (u, v) = texture_rows(slot, if index == 0 { binds } else { &default });
            *pair = [u, v];
        }
        rows.as_flattened()
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    }
}
