# FormPly3D-Core

Der CAD-Kern von [FormPly3D](https://github.com/RetroPeter/FormPly3D): Modellierung, Skizzen mit
Bedingungen, 3D-Ansicht und Dateiformate (STEP, STL, 3MF, OBJ, DXF und das eigene `.formply`).
Reines Rust, ohne Oberfläche – die App legt ihre Bedienung darüber.

[English](README.en.md)

## Aufbau

```
crates/engine         Befehle und Sitzung: jede Änderung am Modell ist ein Befehl
crates/doc            das Design: Schritte (Features), Skizzen, Dateiformat und seine Versionen
crates/sketch         Skizzen und ihr Löser
crates/kernel         Volumenkörper-Operationen über plycore
crates/io             Import und Export
crates/viewport*      Szene, Kamera und GPU-Darstellung
plycore/              B-Rep-Geometriekern (eigener Cargo-Workspace)
vendor/               egui und winit mit kleinen Anpassungen (Apple Pencil, Bildschirmgröße)
```

## Bauen

Der Kern wird als Teil von FormPly3D gebaut (Git-Submodul unter `third_party/core`). Einzeln:

```bash
cargo check --workspace
```

## Lizenz

MIT oder Apache-2.0, nach Wahl ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
Herkunft und Hinweise der übernommenen Teile stehen in [NOTICE](NOTICE), die Lizenzen der
Rust-Abhängigkeiten in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

© 2026 Peter Schäfer (Peter Klecks)
