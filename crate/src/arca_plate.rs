use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, cylinder_step, extruded_profile, number,
    polygon, round, sketch_step,
};

#[derive(Debug, Clone)]
pub struct ArcaPlateRequest {
    pub length: f64,
    pub thickness: f64,
    pub safety_stops: bool,
    pub anti_twist_lip: bool,
}

pub fn request(params: &Value) -> Result<ArcaPlateRequest, PlanError> {
    Ok(ArcaPlateRequest {
        length: number(params, "length", 70.0, (40.0, 150.0))?,
        thickness: number(params, "thickness", 10.0, (8.0, 14.0))?,
        safety_stops: boolean(params, "safety_stops", true)?,
        anti_twist_lip: boolean(params, "anti_twist_lip", true)?,
    })
}

pub fn steps(r: &ArcaPlateRequest, origin_x: f64) -> Vec<Step> {
    // 38 mm Arca-Swiss 45-degree dovetail profile on XZ plane, extruded along +Y = length.
    // On XZ plane: sketch x = +X, sketch y = -Z.
    let w_top = 38.0;
    let dovetail_h = 5.0;
    let w_bot = w_top - 2.0 * dovetail_h;
    let cx = origin_x + w_top / 2.0;

    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        "XZ",
        0.0,
        polygon(&[
            [cx - w_bot / 2.0, 0.0],
            [cx + w_bot / 2.0, 0.0],
            [cx + w_top / 2.0, -dovetail_h],
            [cx + w_top / 2.0, -r.thickness],
            [cx - w_top / 2.0, -r.thickness],
            [cx - w_top / 2.0, -dovetail_h],
        ]),
        r.length,
        0,
        true,
        "Arca-Swiss Plate",
        "new",
    ));

    // Central 1/4"-20 mounting slot (6.6 mm wide)
    let slot_half = (r.length * 0.25).min(18.0);
    let cy = r.length / 2.0;
    out.extend(extruded_profile(
        1,
        "XY",
        -OVERRUN,
        sketch_step(
            "sketch.slot.center_to_center",
            json!({
                "p0": [round(cx), round(cy - slot_half)],
                "p1": [round(cx), round(cy + slot_half)],
                "width": 6.6
            }),
        ),
        r.thickness + 2.0 * OVERRUN,
        0,
        false,
        "",
        "cut",
    ));

    if r.safety_stops {
        for sy in [5.5, r.length - 5.5] {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx, sy, -OVERRUN],
                3.2,
                r.thickness + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    if r.anti_twist_lip {
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [cx - w_top / 2.0, r.length - 4.0, r.thickness],
                [cx + w_top / 2.0, r.length, r.thickness + 4.0],
            ),
            "join",
        ));
    }

    out
}

pub fn reply(r: &ArcaPlateRequest, body: &str) -> Value {
    json!({
        "body": body,
        "width_mm": 38.0,
        "length_mm": round(r.length),
        "thickness_mm": round(r.thickness)
    })
}
