# ayatsuri2d-mcp

Native Rust [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) server built directly on top of [Ayatsuri2D](https://github.com/Ayatsuri2D/ayatsuri_2d)'s `ayatsuri-core`, `ayatsuri-format`, and `ayatsuri-import` crates.

Provides full **read, edit, soft-falloff vertex deformation, keyform pruning / mirroring / 4-corner synthesis, mesh topology inspection & surgical repair, and VTube Studio `.moc3` / `.cmo3` / `.aom` export** over standard MCP stdio JSON-RPC 2.0.

## Tools (24)

- **Project & I/O**: `open_model` (`.aom`/`.cmo3`/`.moc3`/`.psd`/`.kra`/`.clip`), `save_aom`, `save_cmo3`, `export_moc3` (SDK 3.0–5.3, defaults to 5.0 for VTube Studio), `get_model_summary`
- **Inspection**: `list_parameters`, `list_parts`, `list_deformers`, `list_meshes`, `get_object_keys`
- **Keyforms & Curves**: `set_parameter_values`, `add_parameter_keys`, `delete_parameter_keys`, `prune_parameter_keys`, `delete_parameter_binding`, `four_corners`, `mirror_motion`, `set_extended_curve`
- **Geometry & Hierarchy**: `edit_mesh_props`, `deform_mesh_soft` (smooth/linear/sharp soft-falloff radius), `edit_warp_grid`, `create_warp_deformer`
- **Mesh Topology Diagnostics & Repair**: `inspect_mesh_topology`, `repair_mesh_topology`

## Build

Clone `Ayatsuri2D/ayatsuri_2d` alongside this repository so the relative crate paths resolve:

```bash
git clone https://github.com/Ayatsuri2D/ayatsuri_2d.git
git clone https://github.com/KOGGUA-EDIT/ayatsuri2d-mcp.git
cd ayatsuri2d-mcp
cargo build --release
```

## MCP Client Configuration

Add the compiled binary to your MCP client config (e.g. Claude Desktop, Cursor, Antigravity):

```json
{
  "mcpServers": {
    "ayatsuri2d-mcp": {
      "command": "/path/to/ayatsuri2d-mcp/target/release/ayatsuri2d-mcp"
    }
  }
}
```

## License

Licensed under the **GNU General Public License v3.0 (GPL-3.0)** — matching upstream [Ayatsuri2D](https://github.com/Ayatsuri2D/ayatsuri_2d). See [LICENSE](LICENSE) for details.
