use serde_json::{Value, json};

use crate::common::{
    OVERRUN, PlanError, Step, boolean, cylinder_step, extruded_profile, number, polygon, round,
    sketch_step,
};

#[derive(Debug, Clone)]
pub struct NatoRailRequest {
    pub length: f64,
    pub end_stops: bool,
}

pub fn request(params: &Value) -> Result<NatoRailRequest, PlanError> {
    Ok(NatoRailRequest {
        length: number(params, "length", 80.0, (40.0, 150.0))?,
        end_stops: boolean(params, "end_stops", true)?,
    })
}

pub fn steps(r: &NatoRailRequest, origin_x: f64) -> Vec<Step> {
    // 21 mm NATO safety rail profile on XZ plane, extruded along +Y = length.
    let w_outer = 21.0;
    let w_neck = 15.6;
    let total_h = 8.0;
    let cx = origin_x + w_outer / 2.0;

    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        "XZ",
        0.0,
        polygon(&[
            [cx - w_neck / 2.0, 0.0],
            [cx + w_neck / 2.0, 0.0],
            [cx + w_neck / 2.0, -2.5],
            [cx + w_outer / 2.0, -5.2],
            [cx + w_neck / 2.0, -total_h],
            [cx - w_neck / 2.0, -total_h],
            [cx - w_outer / 2.0, -5.2],
            [cx - w_neck / 2.0, -2.5],
        ]),
        r.length,
        0,
        true,
        "NATO Rail",
        "new",
    ));

    // Dual 1/4"-20 mounting slots
    let cy = r.length / 2.0;
    let slot_span = ((r.length - 30.0) / 4.0).clamp(6.0, 16.0);
    for (idx, sy) in [(1_usize, cy - r.length * 0.22), (2_usize, cy + r.length * 0.22)] {
        out.extend(extruded_profile(
            idx,
            "XY",
            -OVERRUN,
            sketch_step(
                "sketch.slot.center_to_center",
                json!({
                    "p0": [round(cx), round(sy - slot_span * 0.5)],
                    "p1": [round(cx), round(sy + slot_span * 0.5)],
                    "width": 6.6
                }),
            ),
            total_h + 2.0 * OVERRUN,
            0,
            false,
            "",
            "cut",
        ));
    }

    if r.end_stops {
        for sy in [4.0, r.length - 4.0] {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx, sy, total_h],
                3.2,
                3.5,
                None,
                "join",
            ));
        }
    }

    out
}

pub fn reply(r: &NatoRailRequest, body: &str) -> Value {
    json!({
        "body": body,
        "rail_width_mm": 21.0,
        "length_mm": round(r.length)
    })
}
