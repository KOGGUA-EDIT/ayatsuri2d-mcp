# ayatsuri2d-mcp

Native Rust MCP server built directly on top of [Ayatsuri2D](https://github.com/Ayatsuri2D/ayatsuri_2d)'s `ayatsuri-core`, `ayatsuri-format`, and `ayatsuri-import` crates.

Provides full **read, edit, soft-falloff deformation, keyform pruning/mirroring/4-corner synthesis, and VTube Studio `.moc3` / `.cmo3` / `.aom` export** over standard MCP stdio JSON-RPC 2.0.

## Tools (22)

- **Project & I/O**: `open_model` (`.aom`/`.cmo3`/`.moc3`/`.psd`/`.kra`/`.clip`), `save_aom`, `save_cmo3`, `export_moc3`, `get_model_summary`
- **Inspection**: `list_parameters`, `list_parts`, `list_deformers`, `list_meshes`, `get_object_keys`
- **Keyforms & Curves**: `set_parameter_values`, `add_parameter_keys`, `delete_parameter_keys`, `prune_parameter_keys`, `delete_parameter_binding`, `four_corners`, `mirror_motion`, `set_extended_curve`
- **Geometry & Hierarchy**: `edit_mesh_props`, `deform_mesh_soft` (smooth/linear/sharp soft-falloff radius), `edit_warp_grid`, `create_warp_deformer`

## Build

```bash
cargo build --release
```
