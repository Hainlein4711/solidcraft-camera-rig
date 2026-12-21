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
    let block_w = if r.layout == "dual-60mm" { 86.0 } else { 28.0 };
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

    let rod_xs = if r.layout == "dual-60mm" {
        vec![cx - 30.0, cx + 30.0]
    } else {
        vec![cx]
    };

    for rx in &rod_xs {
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
        let slit_x0 = if *rx < cx {
            origin_x - OVERRUN
        } else {
            *rx
        };
        let slit_x1 = if *rx < cx {
            *rx
        } else {
            origin_x + block_w + OVERRUN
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
        let pinch_x = if *rx <= cx {
            origin_x + 5.5
        } else {
            origin_x + block_w - 5.5
        };
        out.push(cylinder_step(
            0,
            false,
            "",
            [pinch_x, cy, -OVERRUN],
            5.2,
            r.clamp_height + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    if r.layout == "dual-60mm" {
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
