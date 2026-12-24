use super::{
    EngineResult, ImportedAnimation, ImportedMaterial, ImportedPrimitive, ImportedSkin,
    ImportedTexture, TextureAsset, animation, data, err, primitive, rig, texture,
};
use crate::{
    ComponentScene, EntityId, Material, Mesh, ModelComponent, SceneRenderer, Skeleton,
    SkeletonInstance, SkeletonPose,
};
use std::path::Path;

pub struct ImportedModel {
    files: std::collections::BTreeSet<std::path::PathBuf>,
    skeleton: Skeleton,
    skins: Vec<ImportedSkin>,
    primitives: Vec<ImportedPrimitive>,
    materials: Vec<ImportedMaterial>,
    images: Vec<TextureAsset>,
    textures: Vec<ImportedTexture>,
    animations: Vec<ImportedAnimation>,
}
impl ImportedModel {
    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        let path = path.as_ref().canonicalize().map_err(err)?;
        let extension = path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or_default();
        if !extension.eq_ignore_ascii_case("gltf") && !extension.eq_ignore_ascii_case("glb") {
            return Err(err("Expected .gltf or .glb model"));
        }
        Self::read(&std::fs::read(&path).map_err(err)?, path.parent())
    }
    pub fn from_slice(bytes: &[u8]) -> EngineResult<Self> {
        Self::read(bytes, None)
    }
    fn read(bytes: &[u8], root: Option<&Path>) -> EngineResult<Self> {
        let mut files = Default::default();
        let (doc, buffers) = data::read(bytes, root, &mut files)?;
        let skeleton = rig::skeleton(&doc)?;
        let skins = doc
            .skins()
            .map(|s| rig::skin(s, &buffers))
            .collect::<EngineResult<Vec<_>>>()?;
        let materials = doc
            .materials()
            .map(ImportedMaterial::read)
            .collect::<EngineResult<Vec<_>>>()?;
        let images = texture::images(&doc, &buffers, root, &mut files)?;
        let textures = texture::textures(&doc);
        let animations = doc
            .animations()
            .map(|a| animation::animation(a, &buffers, &skeleton))
            .collect::<EngineResult<Vec<_>>>()?;
        let mut primitives = Vec::new();
        let mut selected = vec![true; doc.nodes().len()];
        if let Some(scene) = doc.default_scene().or_else(|| doc.scenes().next()) {
            selected.fill(false);
            let mut stack: Vec<_> = scene.nodes().collect();
            while let Some(node) = stack.pop() {
                if std::mem::replace(&mut selected[node.index()], true) {
                    return Err(err("Duplicate scene node"));
                }
                stack.extend(node.children());
            }
        }
        for node in doc.nodes().filter(|n| selected[n.index()]) {
            if let Some(mesh) = node.mesh() {
                for p in mesh.primitives() {
                    primitives.push(primitive::primitive(
                        &node, p, &buffers, &skeleton, &skins, &materials,
                    )?);
                }
            }
        }
        if primitives.is_empty() && skins.is_empty() && animations.is_empty() {
            return Err(err("Empty model"));
        }
        Ok(Self {
            files,
            skeleton,
            skins,
            primitives,
            materials,
            images,
            textures,
            animations,
        })
    }
    pub fn external_files(&self) -> &std::collections::BTreeSet<std::path::PathBuf> {
        &self.files
    }
    pub fn skeleton(&self) -> &Skeleton {
        &self.skeleton
    }
    pub fn skins(&self) -> &[ImportedSkin] {
        &self.skins
    }
    pub fn primitives(&self) -> &[ImportedPrimitive] {
        &self.primitives
    }
    pub fn materials(&self) -> &[ImportedMaterial] {
        &self.materials
    }
    pub fn textures(&self) -> &[ImportedTexture] {
        &self.textures
    }
    pub fn images(&self) -> &[TextureAsset] {
        &self.images
    }
    pub fn animations(&self) -> &[ImportedAnimation] {
        &self.animations
    }
    pub fn meshes(&self) -> impl ExactSizeIterator<Item = &Mesh> {
        self.primitives.iter().map(|p| &p.mesh)
    }
    pub fn instantiate(
        &self,
        scene: &mut ComponentScene,
        parent: Option<EntityId>,
        first_mesh: usize,
    ) -> EngineResult<SkeletonInstance> {
        first_mesh
            .checked_add(self.primitives.len())
            .ok_or_else(|| err("Mesh offset overflow"))?;
        let instance = scene.instantiate_skeleton(&self.skeleton, parent)?;
        for (i, p) in self.primitives.iter().enumerate() {
            let id = scene.create_entity(p.name.as_deref().unwrap_or("Primitive"));
            let owner = if p.skin.is_some() {
                parent
            } else {
                Some(instance.entities()[p.node])
            };
            scene.set_parent(id, owner)?;
            let material = p.material.map_or(
                Material {
                    albedo: [1.; 3],
                    metallic: 1.,
                    roughness: 1.,
                    emission: 0.,
                },
                |index| self.materials[index].factors(),
            );
            scene
                .entity_mut(id)
                .unwrap()
                .set_model(ModelComponent::new(first_mesh + i, material));
        }
        Ok(instance)
    }
    pub fn update_deformations(
        &self,
        renderer: &mut SceneRenderer,
        first_mesh: usize,
        pose: &SkeletonPose,
    ) -> EngineResult<()> {
        if !self.skeleton.same_rig(pose.skeleton())
            || first_mesh.checked_add(self.primitives.len()).is_none()
        {
            return Err(err("Invalid model pose or mesh offset"));
        }
        for (i, p) in self.primitives.iter().enumerate() {
            if p.skin.is_some() {
                renderer.set_skin_pose(first_mesh + i, pose)?;
            }
            if !p.morph_weights.is_empty() {
                renderer.set_morph_weights(first_mesh + i, &p.morph_weights)?;
            }
        }
        Ok(())
    }
}
