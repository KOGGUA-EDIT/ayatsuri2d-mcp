use std::path::Path;

use ayatsuri_core::{edit, keyform};
use ayatsuri_format::model::{Binding, CurveKind, DeformerKind};
use ayatsuri_import::{Cmo3Export, export_warnings, to_cmo3, to_moc3, to_physics3};
use serde_json::{Value, json};

use crate::state::Session;

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "open_model",
            "description": "Open a Live2D/Ayatsuri2D model file (.aom, .cmo3, .moc3, .psd, .kra, or .clip) into the active MCP session.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Absolute path to the model or artwork file." }
                },
                "required": ["path"]
            }
        },
        {
            "name": "save_aom",
            "description": "Save the current session as a self-contained Ayatsuri2D .aom project file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Destination .aom file path." }
                },
                "required": ["path"]
            }
        },
        {
            "name": "save_cmo3",
            "description": "Save the current session as a Live2D Cubism Editor .cmo3 project file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Destination .cmo3 file path." }
                },
                "required": ["path"]
            }
        },
        {
            "name": "export_moc3",
            "description": "Export a complete VTube Studio ready bundle (.moc3, .model3.json, .physics3.json, .cdi3.json, and texture PNGs) to a directory.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "out_dir": { "type": "string", "description": "Output directory path." },
                    "name": { "type": "string", "description": "Base filename (e.g. 'sayaka_miki_v9'). Defaults to current model name." },
                    "version": { "type": "string", "description": "Target moc3 version: '3.0', '3.3', '4.0', '4.2', '5.0' (default, best for VTS), or '5.3'." }
                },
                "required": ["out_dir"]
            }
        },
        {
            "name": "get_model_summary",
            "description": "Get an overview of the currently loaded model (canvas size, parts/deformers/meshes/parameters/textures/physics counts).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "list_parameters",
            "description": "List all parameters in the model with index, id, display name, min, max, default, repeat, blend_shape, and current live value.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string", "description": "Optional case-insensitive substring filter on id or name." }
                }
            }
        },
        {
            "name": "list_parts",
            "description": "List all parts in the model with index, id, display name, parent, visible, and bound parameter count.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string", "description": "Optional case-insensitive substring filter." }
                }
            }
        },
        {
            "name": "list_deformers",
            "description": "List all deformers with index, id, display name, kind (Warp/Rotation/Bone), parent, and bound parameter axes/key counts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string", "description": "Optional case-insensitive substring filter." }
                }
            }
        },
        {
            "name": "list_meshes",
            "description": "List all ArtMeshes with index, id, display name, parent deformer/part, vertex count, clipping masks, draw order, opacity, and bound parameter axes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string", "description": "Optional case-insensitive substring filter." }
                }
            }
        },
        {
            "name": "get_object_keys",
            "description": "Inspect exact bound parameters, key values, keyform count, and extended interpolation curves for a part, deformer, or mesh.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Index (integer) or id/display name (string)." }
                },
                "required": ["target_type", "target"]
            }
        },
        {
            "name": "set_parameter_values",
            "description": "Set one or more live parameter values in the session (used to target keyforms for deformation/inspection).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "values": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "parameter": { "description": "Parameter index, id, or display name." },
                                "value": { "type": "number" }
                            },
                            "required": ["parameter", "value"]
                        }
                    }
                },
                "required": ["values"]
            }
        },
        {
            "name": "add_parameter_keys",
            "description": "Add one or more key values on a parameter for a part, deformer, or mesh (automatically resamples & interpolates existing keyforms).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "parameter": { "description": "Parameter index, id, or display name." },
                    "keys": { "type": "array", "items": { "type": "number" } }
                },
                "required": ["target_type", "target", "parameter", "keys"]
            }
        },
        {
            "name": "delete_parameter_keys",
            "description": "Delete one or more specific key values on a parameter for a part, deformer, or mesh.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "parameter": { "description": "Parameter index, id, or display name." },
                    "keys": { "type": "array", "items": { "type": "number" } }
                },
                "required": ["target_type", "target", "parameter", "keys"]
            }
        },
        {
            "name": "prune_parameter_keys",
            "description": "Keep ONLY the specified key values on a parameter for a part, deformer, or mesh, deleting all other intermediate keys (e.g. prune a 9-key axis down to [-30, 0, 30] in one call).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "parameter": { "description": "Parameter index, id, or display name." },
                    "keep_keys": { "type": "array", "items": { "type": "number" }, "description": "Exact key values to retain." }
                },
                "required": ["target_type", "target", "parameter", "keep_keys"]
            }
        },
        {
            "name": "delete_parameter_binding",
            "description": "Completely unbind a parameter from an object, collapsing it to the parameter's default value.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "parameter": { "description": "Parameter index, id, or display name." }
                },
                "required": ["target_type", "target", "parameter"]
            }
        },
        {
            "name": "four_corners",
            "description": "Run Automatic Generation of Four Corner Forms (四角形状合成) for an object bound on two parameters.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "param_a": { "description": "Horizontal parameter (index, id, or name)." },
                    "param_b": { "description": "Vertical parameter (index, id, or name)." },
                    "reference": { "type": "string", "enum": ["default", "centre"], "default": "default" },
                    "overwrite": { "type": "array", "items": { "type": "boolean" }, "description": "4 booleans [top_left, top_right, bottom_left, bottom_right]. Defaults to [true,true,true,true]." }
                },
                "required": ["target_type", "target", "param_a", "param_b"]
            }
        },
        {
            "name": "mirror_motion",
            "description": "Run Motion Mirroring (动作镜像) across a parameter's default value (e.g. copy +30 right turn to -30 left turn).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "parameter": { "description": "Parameter index, id, or name." },
                    "from_key": { "type": "number", "description": "Source key value to mirror from (e.g. 30.0)." },
                    "horizontal": { "type": "boolean", "default": true },
                    "vertical": { "type": "boolean", "default": false }
                },
                "required": ["target_type", "target", "parameter", "from_key"]
            }
        },
        {
            "name": "set_extended_curve",
            "description": "Set or clear extended curve interpolation ('ellipse', 'sns', or 'none') on a parameter axis of an object.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target_type": { "type": "string", "enum": ["part", "deformer", "mesh"] },
                    "target": { "description": "Object index, id, or display name." },
                    "parameter": { "description": "Parameter index, id, or name." },
                    "kind": { "type": "string", "enum": ["ellipse", "sns", "none"] },
                    "points": { "type": "integer", "default": 4, "description": "Intermediate bake points (1..20)." },
                    "scale": { "type": "number", "default": 1.0, "description": "Ellipse orbit scale (ellipse only)." }
                },
                "required": ["target_type", "target", "parameter", "kind"]
            }
        },
        {
            "name": "edit_mesh_props",
            "description": "Edit properties of an ArtMesh: draw_order, opacity (at current keyform or all keyforms), visible, clipping masks, parent_deformer, or rename.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mesh": { "description": "Mesh index, id, or display name." },
                    "draw_order": { "type": "number", "description": "Set draw order (at keyform or all keyforms if all_keyforms=true)." },
                    "opacity": { "type": "number", "description": "Set opacity 0.0..1.0 (at keyform or all keyforms if all_keyforms=true)." },
                    "keyform": { "type": "integer", "description": "Optional explicit keyform index; defaults to keyform matching current parameter values (or 0)." },
                    "all_keyforms": { "type": "boolean", "default": false, "description": "Apply draw_order/opacity to every keyform of this mesh." },
                    "visible": { "type": "boolean" },
                    "masks": { "type": "array", "items": {}, "description": "Array of clipping mask mesh indices/ids/names (replaces existing masks)." },
                    "parent_deformer": { "description": "New parent deformer index/id/name, or null to unparent." },
                    "rename": { "type": "string", "description": "New mesh ID." }
                },
                "required": ["mesh"]
            }
        },
        {
            "name": "deform_mesh_soft",
            "description": "Deform an ArtMesh's vertices at a keyform with Blender-style soft falloff radius (smooth/linear/sharp). Supports translation (dx, dy) and local scaling (scale_x, scale_y) in model units.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mesh": { "description": "Mesh index, id, or display name." },
                    "keyform": { "type": "integer", "description": "Explicit keyform index (if omitted, uses keyform at current parameter values)." },
                    "center_x": { "type": "number", "description": "Falloff center X in mesh local space (if omitted, uses mesh centroid)." },
                    "center_y": { "type": "number", "description": "Falloff center Y in mesh local space (if omitted, uses mesh centroid)." },
                    "radius": { "type": "number", "description": "Falloff radius; <= 0 applies uniformly (weight=1) to all vertices.", "default": 0.0 },
                    "falloff": { "type": "string", "enum": ["smooth", "linear", "sharp"], "default": "smooth" },
                    "dx": { "type": "number", "default": 0.0 },
                    "dy": { "type": "number", "default": 0.0 },
                    "scale_x": { "type": "number", "default": 1.0 },
                    "scale_y": { "type": "number", "default": 1.0 }
                },
                "required": ["mesh"]
            }
        },
        {
            "name": "edit_warp_grid",
            "description": "Translate or scale a Warp Deformer's control grid at a specific keyform (or current parameter pose), optionally with soft falloff.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "deformer": { "description": "Warp deformer index, id, or display name." },
                    "keyform": { "type": "integer", "description": "Explicit keyform index (if omitted, uses keyform at current parameter values)." },
                    "dx": { "type": "number", "default": 0.0 },
                    "dy": { "type": "number", "default": 0.0 },
                    "scale_x": { "type": "number", "default": 1.0 },
                    "scale_y": { "type": "number", "default": 1.0 }
                },
                "required": ["deformer"]
            }
        },
        {
            "name": "create_warp_deformer",
            "description": "Create a new Warp Deformer wrapping one or more ArtMeshes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "string", "description": "Unique ID for the new deformer." },
                    "meshes": { "type": "array", "items": {}, "description": "List of mesh indices, ids, or names to wrap." },
                    "rows": { "type": "integer", "default": 2 },
                    "cols": { "type": "integer", "default": 2 }
                },
                "required": ["id", "meshes"]
            }
        },
        {
            "name": "inspect_mesh_topology",
            "description": "Inspect an ArtMesh's triangle topology: counts triangles, checks winding consistency (backface-culled flipped triangles), detects interior holes (extra boundary loops), and reports double-sided flag.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mesh": { "description": "Mesh index, id, or display name." }
                },
                "required": ["mesh"]
            }
        },
        {
            "name": "repair_mesh_topology",
            "description": "Repair an ArtMesh's triangle topology without moving any vertices or breaking keyforms: fixes flipped-winding triangles, fills interior polygon holes, and optionally enables double-sided rendering.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mesh": { "description": "Mesh index, id, or display name." },
                    "fix_winding": { "type": "boolean", "default": true },
                    "fill_holes": { "type": "boolean", "default": true },
                    "double_sided": { "type": "boolean", "description": "Optional: explicitly set DOUBLE_SIDED flag on the mesh." }
                },
                "required": ["mesh"]
            }
        }
    ])
}

pub fn call_tool(
    session: &mut Option<Session>,
    name: &str,
    args: &Value,
) -> Result<Value, String> {
    if name == "open_model" {
        let path_str = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or("missing required 'path'")?;
        let (s, extra) = Session::open(Path::new(path_str))?;
        let summary = build_summary(&s);
        *session = Some(s);
        return Ok(json!({ "opened": path_str, "import_info": extra, "summary": summary }));
    }

    let s = session
        .as_mut()
        .ok_or("no model is open; call 'open_model' first")?;

    match name {
        "get_model_summary" => Ok(build_summary(s)),
        "save_aom" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or("missing 'path'")?;
            let bytes = ayatsuri_format::write(&s.payload)
                .map_err(|e| format!("failed to encode .aom: {e}"))?;
            if let Some(p) = Path::new(path).parent() {
                let _ = std::fs::create_dir_all(p);
            }
            std::fs::write(path, &bytes).map_err(|e| format!("failed to write {path}: {e}"))?;
            Ok(json!({ "saved": path, "bytes": bytes.len() }))
        }
        "save_cmo3" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or("missing 'path'")?;
            let p = Path::new(path);
            let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or(&s.payload.meta.name);
            let tex_vecs: Vec<Vec<u8>> = s.payload.textures.iter().map(|b| b.to_vec()).collect();
            let empty_s: Vec<String> = Vec::new();
            let empty_g: Vec<(String, Vec<u32>)> = Vec::new();
            let (pn, partn, mn, dn, pg) = if let Some(d) = &s.payload.display {
                (
                    d.param_names.as_slice(),
                    d.part_names.as_slice(),
                    d.mesh_names.as_slice(),
                    d.deformer_names.as_slice(),
                    d.groups.as_slice(),
                )
            } else {
                (
                    empty_s.as_slice(),
                    empty_s.as_slice(),
                    empty_s.as_slice(),
                    empty_s.as_slice(),
                    empty_g.as_slice(),
                )
            };
            let export = Cmo3Export {
                name: stem,
                model: &s.payload.model,
                textures: &tex_vecs,
                param_names: pn,
                part_names: partn,
                mesh_names: mn,
                deformer_names: dn,
                param_groups: pg,
            };
            let bytes = to_cmo3(&export).map_err(|e| format!("failed to encode .cmo3: {e}"))?;
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::write(p, &bytes).map_err(|e| format!("failed to write {path}: {e}"))?;
            Ok(json!({ "saved": path, "bytes": bytes.len() }))
        }
        "export_moc3" => {
            let out_dir = Path::new(
                args.get("out_dir")
                    .and_then(|v| v.as_str())
                    .ok_or("missing 'out_dir'")?,
            );
            let base = args
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&s.payload.meta.name);
            let ver = Session::parse_export_version(args.get("version").and_then(|v| v.as_str()))?;
            std::fs::create_dir_all(out_dir)
                .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;

            let mut model_copy = s.payload.model.clone();
            if edit::has_curves(&model_copy) {
                edit::bake_curves(&mut model_copy);
            }
            let warnings = export_warnings(&model_copy, ver);
            let moc_bytes =
                to_moc3(&model_copy, ver).map_err(|e| format!("moc3 export failed: {e}"))?;
            let moc_name = format!("{base}.moc3");
            std::fs::write(out_dir.join(&moc_name), &moc_bytes)
                .map_err(|e| format!("write moc3 failed: {e}"))?;

            // Write textures
            let tex_dir_name = format!("{base}.4096");
            let tex_dir = out_dir.join(&tex_dir_name);
            std::fs::create_dir_all(&tex_dir).map_err(|e| format!("mkdir tex failed: {e}"))?;
            let mut tex_refs = Vec::new();
            for (i, tb) in s.payload.textures.iter().enumerate() {
                let fname = format!("texture_{i:02}.png");
                std::fs::write(tex_dir.join(&fname), tb.as_ref())
                    .map_err(|e| format!("write texture {i} failed: {e}"))?;
                tex_refs.push(format!("{tex_dir_name}/{fname}"));
            }

            // Write physics3.json
            let mut phys_ref = None;
            if let Some(rig) = &model_copy.physics {
                let phys_json = to_physics3(rig);
                let pname = format!("{base}.physics3.json");
                std::fs::write(out_dir.join(&pname), phys_json)
                    .map_err(|e| format!("write physics3 failed: {e}"))?;
                phys_ref = Some(pname);
            }

            // Write cdi3.json
            let cdi_name = format!("{base}.cdi3.json");
            let cdi_json = build_cdi3(s);
            std::fs::write(
                out_dir.join(&cdi_name),
                serde_json::to_string_pretty(&cdi_json).unwrap_or_default(),
            )
            .map_err(|e| format!("write cdi3 failed: {e}"))?;

            // Write model3.json
            let mut file_refs = json!({
                "Moc": moc_name,
                "Textures": tex_refs,
                "DisplayInfo": cdi_name
            });
            if let Some(pr) = phys_ref {
                file_refs["Physics"] = json!(pr);
            }
            let blink_ids: Vec<&str> = ["ParamEyeLOpen", "ParamEyeROpen"]
                .into_iter()
                .filter(|id| model_copy.parameters.iter().any(|p| p.id == *id))
                .collect();
            let lip_ids: Vec<&str> = ["ParamMouthOpenY"]
                .into_iter()
                .filter(|id| model_copy.parameters.iter().any(|p| p.id == *id))
                .collect();
            let m3 = json!({
                "Version": 3,
                "FileReferences": file_refs,
                "Groups": [
                    { "Target": "Parameter", "Name": "EyeBlink", "Ids": blink_ids },
                    { "Target": "Parameter", "Name": "LipSync", "Ids": lip_ids }
                ]
            });
            let m3_name = format!("{base}.model3.json");
            std::fs::write(
                out_dir.join(&m3_name),
                serde_json::to_string_pretty(&m3).unwrap_or_default(),
            )
            .map_err(|e| format!("write model3 failed: {e}"))?;

            Ok(json!({
                "out_dir": out_dir.display().to_string(),
                "model3": m3_name,
                "moc3_bytes": moc_bytes.len(),
                "version": ver.label(),
                "textures_written": tex_refs.len(),
                "warnings": warnings
            }))
        }
        "list_parameters" => {
            let filter = args.get("filter").and_then(|v| v.as_str()).map(|x| x.to_ascii_lowercase());
            let items: Vec<Value> = s
                .model()
                .parameters
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let dn = s.param_name(i);
                    if let Some(ref f) = filter {
                        if !p.id.to_ascii_lowercase().contains(f) && !dn.to_ascii_lowercase().contains(f) {
                            return None;
                        }
                    }
                    Some(json!({
                        "index": i,
                        "id": p.id,
                        "name": dn,
                        "min": p.min,
                        "max": p.max,
                        "default": p.default,
                        "value": s.values.get(i).copied().unwrap_or(p.default),
                        "repeat": p.repeat,
                        "blend_shape": p.blend_shape
                    }))
                })
                .collect();
            Ok(json!({ "count": items.len(), "parameters": items }))
        }
        "list_parts" => {
            let filter = args.get("filter").and_then(|v| v.as_str()).map(|x| x.to_ascii_lowercase());
            let items: Vec<Value> = s
                .model()
                .parts
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let dn = s.part_name(i);
                    if let Some(ref f) = filter {
                        if !p.id.to_ascii_lowercase().contains(f) && !dn.to_ascii_lowercase().contains(f) {
                            return None;
                        }
                    }
                    Some(json!({
                        "index": i,
                        "id": p.id,
                        "name": dn,
                        "parent_part": p.parent_part,
                        "visible": p.visible,
                        "bound_axes": binding_summary(s, &p.binding)
                    }))
                })
                .collect();
            Ok(json!({ "count": items.len(), "parts": items }))
        }
        "list_deformers" => {
            let filter = args.get("filter").and_then(|v| v.as_str()).map(|x| x.to_ascii_lowercase());
            let items: Vec<Value> = s
                .model()
                .deformers
                .iter()
                .enumerate()
                .filter_map(|(i, d)| {
                    let dn = s.deformer_name(i);
                    if let Some(ref f) = filter {
                        if !d.id.to_ascii_lowercase().contains(f) && !dn.to_ascii_lowercase().contains(f) {
                            return None;
                        }
                    }
                    let kind = match &d.kind {
                        DeformerKind::Warp(w) => format!("Warp({}x{})", w.cols, w.rows),
                        DeformerKind::Rotation(_) => "Rotation".into(),
                        DeformerKind::Bone(_) => "Bone".into(),
                    };
                    Some(json!({
                        "index": i,
                        "id": d.id,
                        "name": dn,
                        "kind": kind,
                        "parent_deformer": d.parent_deformer,
                        "parent_part": d.parent_part,
                        "visible": d.visible,
                        "keyforms": d.binding.keyform_count(),
                        "bound_axes": binding_summary(s, &d.binding)
                    }))
                })
                .collect();
            Ok(json!({ "count": items.len(), "deformers": items }))
        }
        "list_meshes" => {
            let filter = args.get("filter").and_then(|v| v.as_str()).map(|x| x.to_ascii_lowercase());
            let items: Vec<Value> = s
                .model()
                .art_meshes
                .iter()
                .enumerate()
                .filter_map(|(i, m)| {
                    let dn = s.mesh_name(i);
                    if let Some(ref f) = filter {
                        if !m.id.to_ascii_lowercase().contains(f) && !dn.to_ascii_lowercase().contains(f) {
                            return None;
                        }
                    }
                    Some(json!({
                        "index": i,
                        "id": m.id,
                        "name": dn,
                        "parent_deformer": m.parent_deformer,
                        "parent_part": m.parent_part,
                        "vertex_count": m.vertex_count,
                        "visible": m.visible,
                        "draw_order_0": m.draw_orders.first().copied().unwrap_or(500.0),
                        "opacity_0": m.opacities.first().copied().unwrap_or(1.0),
                        "masks": m.masks,
                        "keyforms": m.binding.keyform_count(),
                        "bound_axes": binding_summary(s, &m.binding)
                    }))
                })
                .collect();
            Ok(json!({ "count": items.len(), "meshes": items }))
        }
        "get_object_keys" => {
            let tt = args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?;
            let tv = args.get("target").ok_or("missing 'target'")?;
            let target = s.resolve_target(tt, tv)?;
            let b = match target {
                edit::Target::Part(i) => &s.model().parts[i].binding,
                edit::Target::Deformer(i) => &s.model().deformers[i].binding,
                edit::Target::ArtMesh(i) => &s.model().art_meshes[i].binding,
            };
            let current_kf = keyform::keyform_at(s.model(), target, &s.values);
            Ok(json!({
                "keyform_count": b.keyform_count(),
                "current_keyform": current_kf,
                "axes": binding_summary(s, b),
                "curves": b.curves.iter().map(|c| json!({
                    "parameter": s.model().parameters.get(c.parameter as usize).map(|p| p.id.as_str()).unwrap_or(""),
                    "kind": format!("{:?}", c.kind)
                })).collect::<Vec<_>>()
            }))
        }
        "set_parameter_values" => {
            let arr = args.get("values").and_then(|v| v.as_array()).ok_or("missing 'values' array")?;
            let mut updated = Vec::new();
            for item in arr {
                let p_idx = s.resolve_param(item.get("parameter").ok_or("missing 'parameter'")?)?;
                let val = item.get("value").and_then(|v| v.as_f64()).ok_or("missing numeric 'value'")? as f32;
                let (pid, clamped) = {
                    let p = &s.model().parameters[p_idx];
                    let c = if p.repeat { val } else { val.clamp(p.min, p.max) };
                    (p.id.clone(), c)
                };
                if let Some(slot) = s.values.get_mut(p_idx) {
                    *slot = clamped;
                }
                updated.push(json!({ "id": pid, "value": clamped }));
            }
            Ok(json!({ "updated": updated }))
        }
        "add_parameter_keys" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let param = s.resolve_param(args.get("parameter").ok_or("missing 'parameter'")?)?;
            let keys: Vec<f32> = args
                .get("keys")
                .and_then(|v| v.as_array())
                .ok_or("missing 'keys'")?
                .iter()
                .filter_map(|v| v.as_f64().map(|x| x as f32))
                .collect();
            let changed = edit::add_keys(s.model_mut(), target, param, &keys);
            let now = keyform::keys_on(s.model(), target, param).unwrap_or_default();
            Ok(json!({ "changed": changed, "keys_now": now }))
        }
        "delete_parameter_keys" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let param = s.resolve_param(args.get("parameter").ok_or("missing 'parameter'")?)?;
            let keys: Vec<f32> = args
                .get("keys")
                .and_then(|v| v.as_array())
                .ok_or("missing 'keys'")?
                .iter()
                .filter_map(|v| v.as_f64().map(|x| x as f32))
                .collect();
            let mut deleted = 0usize;
            for k in keys {
                if edit::delete_key(s.model_mut(), target, param, k) {
                    deleted += 1;
                }
            }
            let now = keyform::keys_on(s.model(), target, param).unwrap_or_default();
            Ok(json!({ "deleted_count": deleted, "keys_now": now }))
        }
        "prune_parameter_keys" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let param = s.resolve_param(args.get("parameter").ok_or("missing 'parameter'")?)?;
            let keep: Vec<f32> = args
                .get("keep_keys")
                .and_then(|v| v.as_array())
                .ok_or("missing 'keep_keys'")?
                .iter()
                .filter_map(|v| v.as_f64().map(|x| x as f32))
                .collect();
            let existing = keyform::keys_on(s.model(), target, param)
                .ok_or("object is not bound on this parameter")?;
            let to_delete: Vec<f32> = existing
                .into_iter()
                .filter(|k| !keep.iter().any(|kk| (*kk - *k).abs() < 1e-3))
                .collect();
            let mut deleted = Vec::new();
            for k in to_delete {
                if edit::delete_key(s.model_mut(), target, param, k) {
                    deleted.push(k);
                }
            }
            let now = keyform::keys_on(s.model(), target, param).unwrap_or_default();
            Ok(json!({ "deleted": deleted, "keys_now": now }))
        }
        "delete_parameter_binding" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let param = s.resolve_param(args.get("parameter").ok_or("missing 'parameter'")?)?;
            let def = s.model().parameters[param].default;
            let ok = edit::delete_binding(s.model_mut(), target, param, def);
            Ok(json!({ "unbound": ok }))
        }
        "four_corners" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let pa = s.resolve_param(args.get("param_a").ok_or("missing 'param_a'")?)?;
            let pb = s.resolve_param(args.get("param_b").ok_or("missing 'param_b'")?)?;
            let cref = match args.get("reference").and_then(|v| v.as_str()).unwrap_or("default") {
                "centre" | "center" => keyform::CornerRef::Centre,
                _ => keyform::CornerRef::Default,
            };
            let mut ow = [true; 4];
            if let Some(arr) = args.get("overwrite").and_then(|v| v.as_array()) {
                for (i, v) in arr.iter().take(4).enumerate() {
                    if let Some(b) = v.as_bool() {
                        ow[i] = b;
                    }
                }
            }
            let ok = keyform::four_corners(s.model_mut(), target, pa, pb, cref, ow);
            Ok(json!({ "synthesized": ok }))
        }
        "mirror_motion" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let param = s.resolve_param(args.get("parameter").ok_or("missing 'parameter'")?)?;
            let from = args.get("from_key").and_then(|v| v.as_f64()).ok_or("missing 'from_key'")? as f32;
            let h = args.get("horizontal").and_then(|v| v.as_bool()).unwrap_or(true);
            let v = args.get("vertical").and_then(|v| v.as_bool()).unwrap_or(false);
            let dst = keyform::mirror_motion(s.model_mut(), target, param, from, h, v);
            Ok(json!({ "mirrored": dst.is_some(), "destination_key": dst }))
        }
        "set_extended_curve" => {
            let target = s.resolve_target(
                args.get("target_type").and_then(|v| v.as_str()).ok_or("missing 'target_type'")?,
                args.get("target").ok_or("missing 'target'")?,
            )?;
            let param = s.resolve_param(args.get("parameter").ok_or("missing 'parameter'")?)?;
            let points = args.get("points").and_then(|v| v.as_u64()).unwrap_or(4).clamp(1, 20) as u8;
            let scale = args.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let kind = match args.get("kind").and_then(|v| v.as_str()).ok_or("missing 'kind'")? {
                "ellipse" => Some(CurveKind::Ellipse { points, scale }),
                "sns" => Some(CurveKind::Sns { points }),
                "none" => None,
                other => return Err(format!("invalid curve kind '{other}'")),
            };
            let changed = edit::set_curve(s.model_mut(), target, param, kind);
            Ok(json!({ "changed": changed }))
        }
        "edit_mesh_props" => {
            let mi = s.resolve_mesh(args.get("mesh").ok_or("missing 'mesh'")?)?;
            let target = edit::Target::ArtMesh(mi);
            let kf_count = s.model().art_meshes[mi].binding.keyform_count().max(1);
            let all_kf = args.get("all_keyforms").and_then(|v| v.as_bool()).unwrap_or(false);
            let kf = args
                .get("keyform")
                .and_then(|v| v.as_u64())
                .map(|x| x as usize)
                .or_else(|| keyform::keyform_at(s.model(), target, &s.values))
                .unwrap_or(0);

            if let Some(vis) = args.get("visible").and_then(|v| v.as_bool()) {
                s.model_mut().art_meshes[mi].visible = vis;
            }
            if let Some(order) = args.get("draw_order").and_then(|v| v.as_f64()) {
                if all_kf {
                    for k in 0..kf_count {
                        edit::set_draw_order(s.model_mut(), target, k, order as f32);
                    }
                } else {
                    edit::set_draw_order(s.model_mut(), target, kf, order as f32);
                }
            }
            if let Some(op) = args.get("opacity").and_then(|v| v.as_f64()) {
                let op = (op as f32).clamp(0.0, 1.0);
                if all_kf {
                    for k in 0..kf_count {
                        edit::set_opacity(s.model_mut(), target, k, op);
                    }
                } else {
                    edit::set_opacity(s.model_mut(), target, kf, op);
                }
            }
            if let Some(arr) = args.get("masks").and_then(|v| v.as_array()) {
                let mut mask_ids = Vec::new();
                for m in arr {
                    mask_ids.push(s.resolve_mesh(m)? as u32);
                }
                edit::set_masks(s.model_mut(), mi, &mask_ids);
            }
            if let Some(pd) = args.get("parent_deformer") {
                let new_parent = if pd.is_null() {
                    None
                } else {
                    Some(s.resolve_deformer(pd)?)
                };
                edit::set_parent(s.model_mut(), edit::Child::Mesh(mi), new_parent);
            }
            if let Some(new_name) = args.get("rename").and_then(|v| v.as_str()) {
                edit::rename_art_mesh(s.model_mut(), mi, new_name);
            }
            Ok(json!({ "ok": true, "mesh_index": mi, "keyform": kf }))
        }
        "deform_mesh_soft" => {
            let mi = s.resolve_mesh(args.get("mesh").ok_or("missing 'mesh'")?)?;
            let target = edit::Target::ArtMesh(mi);
            let kf = args
                .get("keyform")
                .and_then(|v| v.as_u64())
                .map(|x| x as usize)
                .or_else(|| keyform::keyform_at(s.model(), target, &s.values))
                .ok_or("current parameter values are not on an exact keyform; specify 'keyform' or set parameter values to exact keys")?;
            let dx = args.get("dx").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let dy = args.get("dy").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let sx = args.get("scale_x").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let sy = args.get("scale_y").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let radius = args.get("radius").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let falloff = args.get("falloff").and_then(|v| v.as_str()).unwrap_or("smooth");

            let form = keyform::mesh_form_mut(&mut s.model_mut().art_meshes[mi], kf)
                .ok_or_else(|| format!("invalid keyform index {kf}"))?;
            let n = form.len() / 2;
            if n == 0 {
                return Err("mesh has 0 vertices".into());
            }
            let (mut cx, mut cy) = (0.0f32, 0.0f32);
            for i in 0..n {
                cx += form[i * 2];
                cy += form[i * 2 + 1];
            }
            cx /= n as f32;
            cy /= n as f32;
            let cx = args.get("center_x").and_then(|v| v.as_f64()).map(|x| x as f32).unwrap_or(cx);
            let cy = args.get("center_y").and_then(|v| v.as_f64()).map(|x| x as f32).unwrap_or(cy);

            let mut moved = 0usize;
            for i in 0..n {
                let x = form[i * 2];
                let y = form[i * 2 + 1];
                let w = if radius <= 0.0 {
                    1.0
                } else {
                    let dist = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
                    if dist >= radius {
                        0.0
                    } else {
                        let t = 1.0 - dist / radius;
                        match falloff {
                            "linear" => t,
                            "sharp" => t * t,
                            _ => t * t * (3.0 - 2.0 * t), // smoothstep
                        }
                    }
                };
                if w > 0.0 {
                    let nx = cx + (x - cx) * (1.0 + (sx - 1.0) * w) + dx * w;
                    let ny = cy + (y - cy) * (1.0 + (sy - 1.0) * w) + dy * w;
                    form[i * 2] = nx;
                    form[i * 2 + 1] = ny;
                    moved += 1;
                }
            }
            Ok(json!({ "mesh_index": mi, "keyform": kf, "vertices_moved": moved, "center": [cx, cy] }))
        }
        "edit_warp_grid" => {
            let di = s.resolve_deformer(args.get("deformer").ok_or("missing 'deformer'")?)?;
            let target = edit::Target::Deformer(di);
            let kf = args
                .get("keyform")
                .and_then(|v| v.as_u64())
                .map(|x| x as usize)
                .or_else(|| keyform::keyform_at(s.model(), target, &s.values))
                .ok_or("current parameter values are not on an exact keyform; specify 'keyform' or set parameter values")?;
            let dx = args.get("dx").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let dy = args.get("dy").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let sx = args.get("scale_x").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
            let sy = args.get("scale_y").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;

            let DeformerKind::Warp(w) = &mut s.model_mut().deformers[di].kind else {
                return Err("deformer is not a Warp deformer".into());
            };
            let pts = w.grid_points();
            let stride = pts * 2;
            let start = kf * stride;
            let slice = w
                .positions
                .get_mut(start..start + stride)
                .ok_or_else(|| format!("keyform {kf} out of range"))?;
            let (mut cx, mut cy) = (0.0f32, 0.0f32);
            for i in 0..pts {
                cx += slice[i * 2];
                cy += slice[i * 2 + 1];
            }
            cx /= pts.max(1) as f32;
            cy /= pts.max(1) as f32;
            for i in 0..pts {
                slice[i * 2] = cx + (slice[i * 2] - cx) * sx + dx;
                slice[i * 2 + 1] = cy + (slice[i * 2 + 1] - cy) * sy + dy;
            }
            Ok(json!({ "deformer_index": di, "keyform": kf, "points_updated": pts }))
        }
        "create_warp_deformer" => {
            let id = args.get("id").and_then(|v| v.as_str()).ok_or("missing 'id'")?.to_string();
            let arr = args.get("meshes").and_then(|v| v.as_array()).ok_or("missing 'meshes'")?;
            let mut meshes = Vec::new();
            for m in arr {
                meshes.push(s.resolve_mesh(m)?);
            }
            let rows = args.get("rows").and_then(|v| v.as_u64()).unwrap_or(2).clamp(1, 20) as u32;
            let cols = args.get("cols").and_then(|v| v.as_u64()).unwrap_or(2).clamp(1, 20) as u32;
            let idx = edit::create_warp_deformer(s.model_mut(), &meshes, rows, cols, id.clone())
                .ok_or("failed to create warp deformer (check that meshes share a compatible parent)")?;
            Ok(json!({ "deformer_index": idx, "id": id, "rows": rows, "cols": cols }))
        }
        "inspect_mesh_topology" => {
            let mi = s.resolve_mesh(args.get("mesh").ok_or("missing 'mesh'")?)?;
            let m = &s.model().art_meshes[mi];
            let report = analyze_topology(m);
            Ok(report)
        }
        "repair_mesh_topology" => {
            let mi = s.resolve_mesh(args.get("mesh").ok_or("missing 'mesh'")?)?;
            let fix_winding = args.get("fix_winding").and_then(|v| v.as_bool()).unwrap_or(true);
            let fill_holes = args.get("fill_holes").and_then(|v| v.as_bool()).unwrap_or(true);
            let double_sided = args.get("double_sided").and_then(|v| v.as_bool());
            let m = &mut s.model_mut().art_meshes[mi];
            let res = repair_topology(m, fix_winding, fill_holes, double_sided);
            Ok(res)
        }
        other => Err(format!("unknown tool '{other}'")),
    }
}

fn build_summary(s: &Session) -> Value {
    let m = s.model();
    json!({
        "source_path": s.source_path.display().to_string(),
        "name": s.payload.meta.name,
        "canvas": {
            "width": m.canvas.width,
            "height": m.canvas.height,
            "pixels_per_unit": m.canvas.pixels_per_unit
        },
        "counts": {
            "parameters": m.parameters.len(),
            "parts": m.parts.len(),
            "deformers": m.deformers.len(),
            "art_meshes": m.art_meshes.len(),
            "textures": s.payload.textures.len(),
            "expressions": s.payload.expressions.len(),
            "animations": s.payload.animations.len(),
            "has_physics": m.physics.is_some()
        }
    })
}

fn binding_summary(s: &Session, b: &Binding) -> Vec<Value> {
    b.axes
        .iter()
        .map(|a| {
            let pi = a.parameter as usize;
            let pid = s.model().parameters.get(pi).map(|p| p.id.as_str()).unwrap_or("");
            json!({
                "parameter_index": pi,
                "parameter_id": pid,
                "parameter_name": s.param_name(pi),
                "keys": a.keys
            })
        })
        .collect()
}

fn build_cdi3(s: &Session) -> Value {
    let m = s.model();
    let params: Vec<Value> = m
        .parameters
        .iter()
        .enumerate()
        .map(|(i, p)| json!({ "Id": p.id, "GroupId": "", "Name": s.param_name(i) }))
        .collect();
    let parts: Vec<Value> = m
        .parts
        .iter()
        .enumerate()
        .map(|(i, p)| json!({ "Id": p.id, "Name": s.part_name(i) }))
        .collect();
    json!({
        "Version": 3,
        "Parameters": params,
        "ParameterGroups": [],
        "Parts": parts
    })
}

fn tri_area2(coords: &[f32], a: u16, b: u16, c: u16) -> f32 {
    let get = |i: u16| -> (f32, f32) {
        let k = i as usize * 2;
        (
            coords.get(k).copied().unwrap_or(0.0),
            coords.get(k + 1).copied().unwrap_or(0.0),
        )
    };
    let (ax, ay) = get(a);
    let (bx, by) = get(b);
    let (cx, cy) = get(c);
    (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
}

fn loop_area(coords: &[f32], lp: &[u16]) -> f32 {
    let n = lp.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0f32;
    for i in 0..n {
        let a = lp[i] as usize * 2;
        let b = lp[(i + 1) % n] as usize * 2;
        let ax = coords.get(a).copied().unwrap_or(0.0);
        let ay = coords.get(a + 1).copied().unwrap_or(0.0);
        let bx = coords.get(b).copied().unwrap_or(0.0);
        let by = coords.get(b + 1).copied().unwrap_or(0.0);
        sum += ax * by - bx * ay;
    }
    (sum * 0.5).abs()
}

fn find_boundary_loops(indices: &[u16]) -> Vec<Vec<u16>> {
    use std::collections::HashMap;
    let mut edge_count: HashMap<(u16, u16), usize> = HashMap::new();
    let mut directed: Vec<(u16, u16)> = Vec::new();
    for tri in indices.chunks_exact(3) {
        let es = [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])];
        for (u, v) in es {
            let key = if u < v { (u, v) } else { (v, u) };
            *edge_count.entry(key).or_insert(0) += 1;
            directed.push((u, v));
        }
    }
    let mut next_map: HashMap<u16, Vec<u16>> = HashMap::new();
    for (u, v) in directed {
        let key = if u < v { (u, v) } else { (v, u) };
        if edge_count.get(&key).copied().unwrap_or(0) == 1 {
            next_map.entry(u).or_default().push(v);
        }
    }
    let mut loops = Vec::new();
    while let Some(&start) = next_map.keys().min() {
        let mut lp = Vec::new();
        let mut cur = start;
        for _ in 0..10000 {
            lp.push(cur);
            let next_opt = if let Some(vs) = next_map.get_mut(&cur) {
                let v = vs.pop();
                if vs.is_empty() {
                    next_map.remove(&cur);
                }
                v
            } else {
                None
            };
            let Some(nxt) = next_opt else { break };
            if nxt == start {
                break;
            }
            cur = nxt;
        }
        if lp.len() >= 3 {
            loops.push(lp);
        }
    }
    loops
}

fn analyze_topology(m: &ayatsuri_format::model::ArtMesh) -> Value {
    let tris = m.indices.len() / 3;
    let mut uv_pos = 0usize;
    let mut uv_neg = 0usize;
    let mut uv_zero = 0usize;
    let mut pos0_pos = 0usize;
    let mut pos0_neg = 0usize;
    let stride = (m.vertex_count as usize) * 2;
    let pos0 = m.positions.get(0..stride).unwrap_or(&[]);

    for tri in m.indices.chunks_exact(3) {
        let au = tri_area2(&m.uvs, tri[0], tri[1], tri[2]);
        if au > 1e-10 {
            uv_pos += 1;
        } else if au < -1e-10 {
            uv_neg += 1;
        } else {
            uv_zero += 1;
        }
        let ap = tri_area2(pos0, tri[0], tri[1], tri[2]);
        if ap > 1e-10 {
            pos0_pos += 1;
        } else if ap < -1e-10 {
            pos0_neg += 1;
        }
    }

    let mut loops = find_boundary_loops(&m.indices);
    loops.sort_by(|a, b| {
        loop_area(&m.uvs, b)
            .partial_cmp(&loop_area(&m.uvs, a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let hole_loops: Vec<Value> = loops
        .iter()
        .skip(1)
        .map(|lp| json!({ "vertices": lp, "uv_area": loop_area(&m.uvs, lp) }))
        .collect();

    let double_sided = (m.flags & ayatsuri_format::model::flags::DOUBLE_SIDED) != 0;
    json!({
        "id": m.id,
        "vertex_count": m.vertex_count,
        "triangle_count": tris,
        "double_sided": double_sided,
        "uv_winding": { "pos": uv_pos, "neg": uv_neg, "zero": uv_zero },
        "pos0_winding": { "pos": pos0_pos, "neg": pos0_neg },
        "boundary_loop_count": loops.len(),
        "outer_loop_len": loops.first().map(|l| l.len()).unwrap_or(0),
        "interior_holes": hole_loops
    })
}

fn repair_topology(
    m: &mut ayatsuri_format::model::ArtMesh,
    fix_winding: bool,
    fill_holes: bool,
    double_sided: Option<bool>,
) -> Value {
    let mut uv_pos = 0usize;
    let mut uv_neg = 0usize;
    for tri in m.indices.chunks_exact(3) {
        let a = tri_area2(&m.uvs, tri[0], tri[1], tri[2]);
        if a > 1e-10 {
            uv_pos += 1;
        } else if a < -1e-10 {
            uv_neg += 1;
        }
    }
    let want_pos = uv_pos >= uv_neg;
    let mut flipped_fixed = 0usize;
    if fix_winding {
        for tri in m.indices.chunks_exact_mut(3) {
            let a = tri_area2(&m.uvs, tri[0], tri[1], tri[2]);
            if (want_pos && a < -1e-10) || (!want_pos && a > 1e-10) {
                tri.swap(1, 2);
                flipped_fixed += 1;
            }
        }
    }

    let mut tris_added = 0usize;
    if fill_holes {
        let mut loops = find_boundary_loops(&m.indices);
        loops.sort_by(|a, b| {
            loop_area(&m.uvs, b)
                .partial_cmp(&loop_area(&m.uvs, a))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for hole in loops.into_iter().skip(1) {
            if hole.len() < 3 {
                continue;
            }
            // Fan triangulate hole (works cleanly for 3-gon and convex/star-shaped holes)
            let v0 = hole[0];
            for i in 1..(hole.len() - 1) {
                let mut t = [v0, hole[i], hole[i + 1]];
                let a = tri_area2(&m.uvs, t[0], t[1], t[2]);
                if (want_pos && a < 0.0) || (!want_pos && a > 0.0) {
                    t.swap(1, 2);
                }
                m.indices.extend_from_slice(&t);
                tris_added += 1;
            }
        }
    }

    if let Some(ds) = double_sided {
        if ds {
            m.flags |= ayatsuri_format::model::flags::DOUBLE_SIDED;
        } else {
            m.flags &= !ayatsuri_format::model::flags::DOUBLE_SIDED;
        }
    }

    json!({
        "id": m.id,
        "flipped_fixed": flipped_fixed,
        "triangles_added": tris_added,
        "after": analyze_topology(m)
    })
}
