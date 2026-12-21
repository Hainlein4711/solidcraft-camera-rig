use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, extruded_profile, integer,
    number, rectangle, round,
};

#[derive(Debug, Clone)]
pub struct FilterCaseRequest {
    pub filter_od: f64,
    pub filter_count: u32,
    pub wall_thickness: f64,
}

pub fn request(params: &Value) -> Result<FilterCaseRequest, PlanError> {
    let fd = choice(
        params,
        "filter_diameter",
        "77",
        &["49", "52", "58", "67", "72", "77", "82", "custom"],
    )?;
    let filter_od = match fd.as_str() {
        "49" => 52.0,
        "52" => 55.0,
        "58" => 61.0,
        "67" => 70.0,
        "72" => 75.0,
        "77" => 80.5,
        "82" => 85.5,
        _ => number(params, "custom_diameter", 64.0, (35.0, 110.0))?,
    };
    Ok(FilterCaseRequest {
        filter_od,
        filter_count: integer(params, "filter_count", 3, (1, 4))?,
        wall_thickness: number(params, "wall_thickness", 2.4, (2.0, 4.0))?,
    })
}

pub fn steps(r: &FilterCaseRequest, origin_x: f64) -> Vec<Step> {
    let slot_w = r.filter_od + 0.8;
    let slot_pitch = 8.5;
    let slot_t = 6.2;
    let outer_w = slot_w + 2.0 * r.wall_thickness;
    let outer_d = f64::from(r.filter_count) * slot_pitch + 2.0 * r.wall_thickness;
    let outer_h = slot_w * 0.65 + r.wall_thickness;
    let cx = origin_x + outer_w / 2.0;

    let mut out = Vec::new();
    out.extend(extruded_profile(
        0,
        "XY",
        0.0,
        rectangle([origin_x, 0.0], [origin_x + outer_w, outer_d], 4.0),
        outer_h,
        0,
        true,
        "Lens Filter Case",
        "new",
    ));

    // Cut vertical circular/rectangular filter slots
    for i in 0..r.filter_count {
        let sy = r.wall_thickness + slot_pitch / 2.0 + f64::from(i) * slot_pitch;
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(
                cx,
                sy,
                slot_w,
                slot_t,
                r.wall_thickness,
                outer_h + OVERRUN,
            ),
            "cut",
        ));
    }

    // Center finger notch along Y for easy filter pull-out
    out.push(cylinder_step(
        0,
        false,
        "",
        [cx, -OVERRUN, outer_h],
        24.0,
        outer_d + 2.0 * OVERRUN,
        Some([0.0, 1.0, 0.0]),
        "cut",
    ));

    out
}

pub fn reply(r: &FilterCaseRequest, body: &str) -> Value {
    json!({
        "body": body,
        "filter_od_mm": round(r.filter_od),
        "filter_count": r.filter_count
    })
}
