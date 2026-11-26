use std::path::{Path, PathBuf};

use ayatsuri_core::edit::Target;
use ayatsuri_format::model::Model;
use ayatsuri_format::{AomPayload, DisplayInfo, Meta};
use ayatsuri_import::{ExportVersion, from_cmo3, from_moc3, from_paint, from_physics3};

pub struct Session {
    pub source_path: PathBuf,
    pub payload: AomPayload,
    pub values: Vec<f32>,
}

impl Session {
    pub fn open(path: &Path) -> Result<(Self, serde_json::Value), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("model")
            .to_string();

        let (payload, extra_info) = match ext.as_str() {
            "aom" => {
                let p = ayatsuri_format::read(&bytes)
                    .map_err(|e| format!("failed to parse .aom: {e}"))?;
                (p, serde_json::json!({ "format": "aom" }))
            }
            "cmo3" => {
                let c = from_cmo3(&bytes, &stem)
                    .map_err(|e| format!("failed to parse .cmo3: {e}"))?;
                let display = DisplayInfo {
                    param_names: c.param_names,
                    groups: c.param_groups,
                    part_names: c.imported.part_names,
                    mesh_names: c.imported.mesh_names,
                    deformer_names: c.deformer_names,
                    ..DisplayInfo::default()
                };
                let payload = AomPayload {
                    meta: Meta {
                        name: stem,
                        tool: "ayatsuri2d-mcp".into(),
                        ..Meta::default()
                    },
                    model: c.imported.model,
                    textures: c
                        .imported
                        .textures
                        .into_iter()
                        .map(serde_bytes::ByteBuf::from)
                        .collect(),
                    display: Some(display),
                    ..AomPayload::default()
                };
                let info = serde_json::json!({
                    "format": "cmo3",
                    "meshes_within_1px": c.within.0,
                    "meshes_checked": c.within.1,
                    "worst_off": c.off.iter().take(5).map(|(px, id)| serde_json::json!({"id": id, "px": px})).collect::<Vec<_>>(),
                });
                (payload, info)
            }
            "moc3" => {
                let mut model = from_moc3(&bytes)
                    .map_err(|e| format!("failed to parse .moc3: {e}"))?;
                let parent = path.parent().unwrap_or_else(|| Path::new("."));
                let mut textures = Vec::new();
                let mut display = DisplayInfo::default();

                // Load sibling physics3.json if present
                let phys_path = parent.join(format!("{stem}.physics3.json"));
                if let Ok(phys_bytes) = std::fs::read(&phys_path) {
                    if let Ok(rig) = from_physics3(&phys_bytes) {
                        model.physics = Some(rig);
                    }
                }
                // Load sibling cdi3.json display names if present
                let cdi_path = parent.join(format!("{stem}.cdi3.json"));
                if let Ok(cdi_text) = std::fs::read_to_string(&cdi_path) {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&cdi_text) {
                        apply_cdi3(&model, &v, &mut display);
                    }
                }
                // Load textures from sibling .model3.json if present
                let m3_candidates = [
                    parent.join(format!("{stem}.model3.json")),
                    parent.join(format!(
                        "{}.model3.json",
                        parent.file_name().and_then(|s| s.to_str()).unwrap_or(&stem)
                    )),
                ];
                for m3p in m3_candidates {
                    if let Ok(m3_text) = std::fs::read_to_string(&m3p) {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&m3_text) {
                            if let Some(arr) = v
                                .get("FileReferences")
                                .and_then(|f| f.get("Textures"))
                                .and_then(|t| t.as_array())
                            {
                                for t in arr {
                                    if let Some(rel) = t.as_str() {
                                        if let Ok(tb) = std::fs::read(parent.join(rel)) {
                                            textures.push(serde_bytes::ByteBuf::from(tb));
                                        }
                                    }
                                }
                            }
                            break;
                        }
                    }
                }

                let payload = AomPayload {
                    meta: Meta {
                        name: stem,
                        tool: "ayatsuri2d-mcp".into(),
                        ..Meta::default()
                    },
                    model,
                    textures,
                    display: Some(display),
                    ..AomPayload::default()
                };
                (payload, serde_json::json!({ "format": "moc3" }))
            }
            "psd" | "kra" | "clip" => {
                let imp = from_paint(&bytes, &ext)
                    .map_err(|e| format!("failed to import .{ext}: {e}"))?;
                let display = DisplayInfo {
                    part_names: imp.part_names,
                    mesh_names: imp.mesh_names,
                    ..DisplayInfo::default()
                };
                let payload = AomPayload {
                    meta: Meta {
                        name: stem,
                        tool: "ayatsuri2d-mcp".into(),
                        ..Meta::default()
                    },
                    model: imp.model,
                    textures: imp
                        .textures
                        .into_iter()
                        .map(serde_bytes::ByteBuf::from)
                        .collect(),
                    display: Some(display),
                    ..AomPayload::default()
                };
                (
                    payload,
                    serde_json::json!({
                        "format": ext,
                        "skipped_layers": imp.skipped,
                        "scaled_layers": imp.scaled
                    }),
                )
            }
            other => return Err(format!("unsupported extension '.{other}' (expected aom, cmo3, moc3, psd, kra, clip)")),
        };

        let values = payload.model.parameters.iter().map(|p| p.default).collect();
        Ok((
            Self {
                source_path: path.to_path_buf(),
                payload,
                values,
            },
            extra_info,
        ))
    }

    pub fn model(&self) -> &Model {
        &self.payload.model
    }

    pub fn model_mut(&mut self) -> &mut Model {
        &mut self.payload.model
    }

    pub fn param_name(&self, idx: usize) -> String {
        self.payload
            .display
            .as_ref()
            .and_then(|d| d.param_names.get(idx))
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                self.model()
                    .parameters
                    .get(idx)
                    .map(|p| p.id.clone())
                    .unwrap_or_default()
            })
    }

    pub fn part_name(&self, idx: usize) -> String {
        self.payload
            .display
            .as_ref()
            .and_then(|d| d.part_names.get(idx))
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                self.model()
                    .parts
                    .get(idx)
                    .map(|p| p.id.clone())
                    .unwrap_or_default()
            })
    }

    pub fn deformer_name(&self, idx: usize) -> String {
        self.payload
            .display
            .as_ref()
            .and_then(|d| d.deformer_names.get(idx))
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                self.model()
                    .deformers
                    .get(idx)
                    .map(|d| d.id.clone())
                    .unwrap_or_default()
            })
    }

    pub fn mesh_name(&self, idx: usize) -> String {
        self.payload
            .display
            .as_ref()
            .and_then(|d| d.mesh_names.get(idx))
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| {
                self.model()
                    .art_meshes
                    .get(idx)
                    .map(|m| m.id.clone())
                    .unwrap_or_default()
            })
    }

    pub fn resolve_param(&self, key: &serde_json::Value) -> Result<usize, String> {
        if let Some(i) = key.as_u64() {
            let idx = i as usize;
            if idx < self.model().parameters.len() {
                return Ok(idx);
            }
            return Err(format!("parameter index {idx} out of range"));
        }
        let s = key
            .as_str()
            .ok_or_else(|| "parameter must be an integer index or string id/name".to_string())?;
        if let Some(idx) = self.model().parameters.iter().position(|p| p.id == s) {
            return Ok(idx);
        }
        if let Some(d) = &self.payload.display {
            if let Some(idx) = d.param_names.iter().position(|n| n == s) {
                if idx < self.model().parameters.len() {
                    return Ok(idx);
                }
            }
        }
        Err(format!("parameter '{s}' not found"))
    }

    pub fn resolve_mesh(&self, key: &serde_json::Value) -> Result<usize, String> {
        if let Some(i) = key.as_u64() {
            let idx = i as usize;
            if idx < self.model().art_meshes.len() {
                return Ok(idx);
            }
            return Err(format!("mesh index {idx} out of range"));
        }
        let s = key
            .as_str()
            .ok_or_else(|| "mesh must be an integer index or string id/name".to_string())?;
        if let Some(idx) = self.model().art_meshes.iter().position(|m| m.id == s) {
            return Ok(idx);
        }
        if let Some(d) = &self.payload.display {
            if let Some(idx) = d.mesh_names.iter().position(|n| n == s) {
                if idx < self.model().art_meshes.len() {
                    return Ok(idx);
                }
            }
        }
        Err(format!("art mesh '{s}' not found"))
    }

    pub fn resolve_deformer(&self, key: &serde_json::Value) -> Result<usize, String> {
        if let Some(i) = key.as_u64() {
            let idx = i as usize;
            if idx < self.model().deformers.len() {
                return Ok(idx);
            }
            return Err(format!("deformer index {idx} out of range"));
        }
        let s = key
            .as_str()
            .ok_or_else(|| "deformer must be an integer index or string id/name".to_string())?;
        if let Some(idx) = self.model().deformers.iter().position(|d| d.id == s) {
            return Ok(idx);
        }
        if let Some(d) = &self.payload.display {
            if let Some(idx) = d.deformer_names.iter().position(|n| n == s) {
                if idx < self.model().deformers.len() {
                    return Ok(idx);
                }
            }
        }
        Err(format!("deformer '{s}' not found"))
    }

    pub fn resolve_part(&self, key: &serde_json::Value) -> Result<usize, String> {
        if let Some(i) = key.as_u64() {
            let idx = i as usize;
            if idx < self.model().parts.len() {
                return Ok(idx);
            }
            return Err(format!("part index {idx} out of range"));
        }
        let s = key
            .as_str()
            .ok_or_else(|| "part must be an integer index or string id/name".to_string())?;
        if let Some(idx) = self.model().parts.iter().position(|p| p.id == s) {
            return Ok(idx);
        }
        if let Some(d) = &self.payload.display {
            if let Some(idx) = d.part_names.iter().position(|n| n == s) {
                if idx < self.model().parts.len() {
                    return Ok(idx);
                }
            }
        }
        Err(format!("part '{s}' not found"))
    }

    pub fn resolve_target(
        &self,
        target_type: &str,
        target: &serde_json::Value,
    ) -> Result<Target, String> {
        match target_type.to_ascii_lowercase().as_str() {
            "part" => Ok(Target::Part(self.resolve_part(target)?)),
            "deformer" => Ok(Target::Deformer(self.resolve_deformer(target)?)),
            "mesh" | "artmesh" | "art_mesh" => Ok(Target::ArtMesh(self.resolve_mesh(target)?)),
            other => Err(format!(
                "invalid target_type '{other}' (expected 'part', 'deformer', or 'mesh')"
            )),
        }
    }

    pub fn parse_export_version(v: Option<&str>) -> Result<ExportVersion, String> {
        match v.unwrap_or("5.0") {
            "3.0" => Ok(ExportVersion::V3_00),
            "3.3" => Ok(ExportVersion::V3_03),
            "4.0" => Ok(ExportVersion::V4_00),
            "4.2" => Ok(ExportVersion::V4_02),
            "5.0" => Ok(ExportVersion::V5_00),
            "5.3" => Ok(ExportVersion::V5_03),
            other => Err(format!(
                "unsupported moc3 version '{other}' (expected 3.0, 3.3, 4.0, 4.2, 5.0, or 5.3)"
            )),
        }
    }
}

fn apply_cdi3(model: &Model, cdi: &serde_json::Value, display: &mut DisplayInfo) {
    if let Some(params) = cdi.get("Parameters").and_then(|v| v.as_array()) {
        display.param_names = vec![String::new(); model.parameters.len()];
        for item in params {
            if let (Some(id), Some(name)) = (
                item.get("Id").and_then(|v| v.as_str()),
                item.get("Name").and_then(|v| v.as_str()),
            ) {
                if let Some(i) = model.parameters.iter().position(|p| p.id == id) {
                    display.param_names[i] = name.to_string();
                }
            }
        }
    }
    if let Some(parts) = cdi.get("Parts").and_then(|v| v.as_array()) {
        display.part_names = vec![String::new(); model.parts.len()];
        for item in parts {
            if let (Some(id), Some(name)) = (
                item.get("Id").and_then(|v| v.as_str()),
                item.get("Name").and_then(|v| v.as_str()),
            ) {
                if let Some(i) = model.parts.iter().position(|p| p.id == id) {
                    display.part_names[i] = name.to_string();
                }
            }
        }
    }
}
