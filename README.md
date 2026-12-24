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

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/camera-rig) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-camera-rig/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Camera Rig is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
