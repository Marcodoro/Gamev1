//! Shared palette and startup asset resolution. No asset lookups in pointer systems.
use super::{geometry, mannequin::Form, procedure::Shape};
use bevy::prelude::*;
use std::collections::HashMap;

pub const CHARCOAL: Color = Color::srgb_u8(14, 19, 20);
pub const SLATE: Color = Color::srgb_u8(51, 64, 69);
pub const DRAPE: Color = Color::srgb_u8(47, 88, 102);
pub const COTTON: Color = Color::srgb_u8(184, 181, 165);
pub const STEEL: Color = Color::srgb_u8(176, 189, 193);
pub const MATTE: f32 = 0.93;
pub const METAL_ROUGHNESS: f32 = 0.49;
pub const METALNESS: f32 = 0.68;
pub const SIDES: u32 = 8;
pub const HEX: u32 = 6;
pub const RIM: u32 = 12;

pub fn flat(mut mesh: Mesh) -> Mesh {
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}
pub fn metal() -> StandardMaterial {
    StandardMaterial {
        base_color: STEEL,
        metallic: METALNESS,
        perceptual_roughness: METAL_ROUGHNESS,
        ..default()
    }
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum MeshId {
    Body(Form),
    Prop(Shape),
    Bevel,
    Hex,
    Loop,
    Blade,
    Drop,
}
#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum MeshSource {
    Procedural(MeshId),
    // A labelled primitive, e.g. "models/item.glb#Mesh0/Primitive0".
    #[expect(dead_code, reason = "Asset slot for artist-authored meshes")]
    Gltf(&'static str),
}
#[derive(Default)]
pub struct MeshCache {
    meshes: HashMap<MeshSource, Handle<Mesh>>,
    matte: HashMap<[u32; 4], Handle<StandardMaterial>>,
    server: Option<AssetServer>,
}
impl MeshCache {
    pub fn new(server: &AssetServer) -> Self {
        Self { server: Some(server.clone()), ..default() }
    }
    pub fn resolve(&mut self, source: MeshSource, assets: &mut Assets<Mesh>) -> Handle<Mesh> {
        use MeshId::*;
        self.meshes
            .entry(source)
            .or_insert_with(|| match source {
                MeshSource::Gltf(path) => {
                    self.server.as_ref().expect("GLB source requires AssetServer").load(path)
                }
                MeshSource::Procedural(id) => assets.add(match id {
                    Body(form) => form.mesh(),
                    Prop(shape) => geometry::prop(shape),
                    Bevel => geometry::rounded(),
                    Hex => flat(Cylinder::new(0.5, 1.).mesh().resolution(HEX).build()),
                    Loop => flat(
                        Torus::new(0.265, 0.5)
                            .mesh()
                            .major_resolution(SIDES as usize)
                            .minor_resolution(4)
                            .build(),
                    ),
                    Blade => geometry::blade(),
                    Drop => flat(Sphere::new(1.).mesh().ico(0).unwrap()),
                }),
            })
            .clone()
    }
    pub fn matte(
        &mut self,
        color: Color,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let c = color.to_srgba();
        let k = [c.red, c.green, c.blue, c.alpha].map(f32::to_bits);
        self.matte
            .entry(k)
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: MATTE,
                    ..default()
                })
            })
            .clone()
    }
    pub fn get(&mut self, id: MeshId, assets: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.resolve(MeshSource::Procedural(id), assets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cached_parts_share_faces_and_handles() {
        let mut lib = MeshCache::default();
        let mut meshes = Assets::default();
        let mut materials = Assets::default();
        assert_eq!(lib.matte(COTTON, &mut materials), lib.matte(COTTON, &mut materials));
        for id in [MeshId::Body(Form::Head), MeshId::Bevel, MeshId::Prop(Shape::Bolt), MeshId::Hex] {
            let h = lib.get(id, &mut meshes);
            assert_eq!(h, lib.get(id, &mut meshes));
            let m = meshes.get(&h).unwrap();
            assert!(m.indices().is_none());
            assert!(
                m.attribute(Mesh::ATTRIBUTE_NORMAL)
                    .unwrap()
                    .as_float3()
                    .unwrap()
                    .chunks_exact(3)
                    .all(|n| n[0] == n[1] && n[1] == n[2] && Vec3::from(n[0]).is_normalized())
            );
        }
        assert_eq!(meshes.len(), 4);
    }
}
