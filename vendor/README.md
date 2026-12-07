# vendor

Third-party crates kept here with local changes; each keeps its own licence (`LICENSE*` in its
folder). The workspaces of FormPly3D-Core and FormPly3D point `[patch.crates-io]` at them.

- **egui 0.37.0** (`vendor/egui`): egui-wgpu keeps OpenGL pipelines, resolve textures and CAD
  callbacks at the same sample count; touches made with the Apple Pencil get their own device id
  (`egui_winit::PEN_DEVICE`).
- **winit 0.30** (`vendor/winit`): trackpad pinch and rotation gestures on Wayland; on iOS the
  window is the whole screen (not only the safe area), and palm rejection while the Apple Pencil
  is down.
