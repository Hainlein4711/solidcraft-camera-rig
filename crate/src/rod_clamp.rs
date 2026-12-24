use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct RodClampRequest {
    pub layout: String,
    pub rod_clearance: f64,
    pub clamp_height: f64,
}

pub fn request(params: &Value) -> Result<RodClampRequest, PlanError> {
    Ok(RodClampRequest {
        layout: choice(params, "layout", "dual-60mm", &["single", "dual-60mm"])?,
        rod_clearance: number(params, "rod_clearance", 0.2, (0.1, 0.5))?,
        clamp_height: number(params, "clamp_height", 24.0, (18.0, 35.0))?,
    })
}

pub fn steps(r: &RodClampRequest, origin_x: f64) -> Vec<Step> {
    let bore = 15.0 + r.rod_clearance;
    let dual = r.layout == "dual-60mm";
    // The M5 pinch screw passes beside the rod: bore, 1.2 mm of material, screw, 3 mm to the edge.
    let screw_d = 5.2;
    let to_screw = round(bore / 2.0 + 1.2 + screw_d / 2.0);
    let to_edge = round(to_screw + screw_d / 2.0 + 3.0);
    let closed_side = round(bore / 2.0 + 4.0);
    let block_w = round(to_edge + if dual { 60.0 + to_edge } else { closed_side });
    let block_d = 22.0;
    let cx = origin_x + block_w / 2.0;
    let cy = block_d / 2.0;

    let mut out = Vec::new();
    out.push(block_step(
        0,
        true,
        "15 mm Rod Clamp",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + block_w, block_d, r.clamp_height]),
        "new",
    ));

    // Each rod with the side its slit opens to: outwards.
    let rods = if dual {
        vec![(cx - 30.0, -1.0), (cx + 30.0, 1.0)]
    } else {
        vec![(origin_x + closed_side, 1.0)]
    };

    for (rx, side) in &rods {
        // 15 mm rod bore along Y
        out.push(cylinder_step(
            0,
            false,
            "",
            [*rx, -OVERRUN, r.clamp_height / 2.0],
            bore,
            block_d + 2.0 * OVERRUN,
            Some([0.0, 1.0, 0.0]),
            "cut",
        ));
        // Side clamping slit + M5 pinch screw bore
        let (slit_x0, slit_x1) = if *side < 0.0 {
            (origin_x - OVERRUN, *rx)
        } else {
            (*rx, origin_x + block_w + OVERRUN)
        };
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [slit_x0, -OVERRUN, r.clamp_height / 2.0 - 0.9],
                [slit_x1, block_d + OVERRUN, r.clamp_height / 2.0 + 0.9],
            ),
            "cut",
        ));
        out.push(cylinder_step(
            0,
            false,
            "",
            [rx + side * to_screw, cy, -OVERRUN],
            screw_d,
            r.clamp_height + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    if dual {
        // Center 1/4"-20 mounting hole
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, cy, -OVERRUN],
            6.6,
            r.clamp_height + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &RodClampRequest, body: &str) -> Value {
    json!({
        "body": body,
        "layout": r.layout,
        "rod_bore_mm": round(15.0 + r.rod_clearance),
        "spacing_mm": if r.layout == "dual-60mm" { 60.0 } else { 0.0 }
    })
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, X};

    /// The pinch screw crosses the slit beside the rod, not through it, and closes the clamp.
    #[test]
    fn pinch_screw_closes_the_slit_beside_the_rod() {
        for layout in ["single", "dual-60mm"] {
            for clearance in [0.1, 0.2, 0.5] {
                let r = request(&json!({"layout": layout, "rod_clearance": clearance})).unwrap();
                let m = Model::new(&steps(&r, 0.0), 0);
                let (h, y) = (r.clamp_height, 11.0);
                let width = m.runs([-1.0, 0.5, 0.5], X, 200.0)[0].1 - 1.0;
                let bores = m.gaps([-1.0, 0.5, h / 2.0 + 1.5], X, 200.0);
                assert_eq!(bores.len(), if layout == "single" { 1 } else { 2 });
                if layout != "single" {
                    let mid = |b: (f64, f64)| (b.0 + b.1) / 2.0;
                    assert!((mid(bores[1]) - mid(bores[0]) - 60.0).abs() < 0.05);
                }
                for (i, (a, b)) in bores.iter().map(|(a, b)| (a - 1.0, b - 1.0)).enumerate() {
                    let left = layout != "single" && i == 0;
                    // The slit runs from the rod to the outside on one side only.
                    let (open, shut) = if left { ((0.0, a), (b, b + 4.0)) } else { ((b, width), (a - 4.0, a)) };
                    assert!(m.clear([open.0 + 0.01, y, h / 2.0], X, open.1 - open.0 - 0.02), "{layout}: slit closed");
                    assert!(m.solid([(shut.0 + shut.1) / 2.0, y, h / 2.0]), "{layout}: rod not held");
                    // Beside the rod: material, screw, material.
                    let row = [open.0 + 0.01, y, h / 2.0 + 1.5];
                    let screw = m.gaps(row, X, open.1 - open.0 - 0.02);
                    assert_eq!(screw.len(), 1, "{layout}: screw cuts into the rod bore");
                    assert!((screw[0].1 - screw[0].0 - 5.2).abs() < 0.06);
                    let walls = m.runs(row, X, open.1 - open.0 - 0.02);
                    assert!(walls.iter().all(|(a, b)| b - a >= 1.0), "{layout}: thin walls {walls:?}");
                }
            }
        }
    }
}
