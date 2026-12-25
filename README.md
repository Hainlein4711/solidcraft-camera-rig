# Camera Rig for SolidCraft

![Camera Rig overview](images/workshop-card.png)

Modular cinema and photography rig parts in clean-room Rust/WebAssembly: 38 mm Arca-Swiss 45° dovetail plates, 15 mm LWS single and dual (60 mm) rod clamps, ISO 518 cold-shoe receivers and feet, 21 mm NATO safety rails, and multi-slot lens filter cases.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [Camera Rig on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/camera-rig) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-camera-rig
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Camera Rig** drop-down.

| Tool | In the Camera Rig drop-down | Description |
|---|---|---|
| `arca-plate` | **38 mm Arca-Swiss Quick-Release Plate** | 38 mm 45° dovetail plate with central `1/4"-20` slot, optional M3 safety-stop bores, and anti-twist lip. |
| `rod-clamp-15mm` | **15 mm LWS Rod Clamp** | Single or dual 15 mm rod clamp (60 mm center-to-center LWS spacing) with pinch slits and M5/`1/4"-20` bores. The M5 pinch screw passes beside the rod and closes the slit. |
| `cold-shoe-mount` | **ISO 518 Cold Shoe Mount** | Cold-shoe receiver (18.8 mm channel with rear stop) or adapter foot (18.4 mm) with `1/4"-20` or M4 bore. |
| `nato-rail` | **21 mm NATO Safety Rail** | 21 mm NATO rail with dual `1/4"-20` slots and optional safety end-stop pins. |
| `lens-filter-case` | **Camera Lens Filter Case** | Multi-slot protective case for 49–82 mm or custom camera lens filters with top finger notch. |

## In SolidCraft

![Camera Rig in SolidCraft](images/in-app.png)

## Previews

| 38 mm Arca-Swiss Plate | 15 mm LWS Rod Clamp | Cold Shoe Receiver |
|---|---|---|
| ![38 mm Arca-Swiss plate](images/arca-plate.png) | ![15 mm LWS dual 60 mm rod clamp](images/rod-clamp.png) | ![ISO 518 cold shoe receiver](images/cold-shoe-receiver.png) |

| Cold Shoe Foot | 21 mm NATO Rail | 77 mm Filter Case |
|---|---|---|
| ![ISO 518 cold shoe foot](images/cold-shoe-foot.png) | ![21 mm NATO safety rail](images/nato-rail.png) | ![3-slot 77 mm lens filter case](images/filter-case.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts)** — Action-cam standoff mounts and TPU drone brackets.
- **[Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets)** — General L-brackets, U-saddle clamps, and desk C-clamps.
- **[Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts)** — Dovetail bars and focus masks when the camera goes on a telescope.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/camera-rig) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-camera-rig/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Camera Rig is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
