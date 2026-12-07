# FormPly3D-Core

The CAD kernel of [FormPly3D](https://github.com/RetroPeter/FormPly3D): modelling, constrained
sketches, the 3D view and file formats (STEP, STL, 3MF, OBJ, DXF and its own `.formply`). Pure
Rust, without an interface – the app puts its own on top.

[Deutsch](README.md)

## Layout

```
crates/engine         commands and the session: every change to the model is a command
crates/doc            the design: steps (features), sketches, the file format and its versions
crates/sketch         sketches and their solver
crates/kernel         solid operations on top of plycore
crates/io             import and export
crates/viewport*      scene, camera and GPU drawing
plycore/              B-rep geometry kernel (its own Cargo workspace)
vendor/               egui and winit with small changes (Apple Pencil, screen size)
```

## Building

The core is built as part of FormPly3D (Git submodule at `third_party/core`). On its own:

```bash
cargo check --workspace
```

## Licence

MIT or Apache-2.0, at your option ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
The origin and notices of the material taken over are in [NOTICE](NOTICE), the licences of the
Rust dependencies in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

© 2026 Peter Schäfer (Peter Klecks)
