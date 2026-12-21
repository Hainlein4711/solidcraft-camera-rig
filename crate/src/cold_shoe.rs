use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct ColdShoeRequest {
    pub kind: String,
    pub base_height: f64,
    pub center_bore: String,
}

pub fn request(params: &Value) -> Result<ColdShoeRequest, PlanError> {
    Ok(ColdShoeRequest {
        kind: choice(params, "kind", "receiver", &["receiver", "foot"])?,
        base_height: number(params, "base_height", 8.0, (5.0, 20.0))?,
        center_bore: choice(
            params,
            "center_bore",
            "quarter-20",
            &["quarter-20", "m4", "none"],
        )?,
    })
}

pub fn steps(r: &ColdShoeRequest, origin_x: f64) -> Vec<Step> {
    let mut out = Vec::new();
    let (w, d) = (24.0, 24.0);
    let cx = origin_x + w / 2.0;
    let cy = d / 2.0;

    if r.kind == "receiver" {
        let total_h = r.base_height + 4.5;
        out.push(block_step(
            0,
            true,
            "Cold Shoe Receiver",
            &Block::new([origin_x, 0.0, 0.0], [origin_x + w, d, total_h]),
            "new",
        ));
        // Inner 18.8 mm shoe channel (open at +Y, closed 2.5 mm stop at Y=0)
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [cx - 9.4, 2.5, r.base_height],
                [cx + 9.4, d + OVERRUN, total_h - 1.8],
            ),
            "cut",
        ));
        // Top 12.6 mm slot opening
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [cx - 6.3, 2.5, r.base_height],
                [cx + 6.3, d + OVERRUN, total_h + OVERRUN],
            ),
            "cut",
        ));
        if r.center_bore != "none" {
            let bd = if r.center_bore == "quarter-20" { 6.6 } else { 4.3 };
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx, cy, -OVERRUN],
                bd,
                r.base_height + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    } else {
        // ISO 518 cold-shoe foot (18.4 x 18.4 x 2.0 mm flange + 12.0 mm stem + top base)
        out.push(block_step(
            0,
            true,
            "Cold Shoe Foot",
            &Block::centred(cx, cy, 18.4, 18.4, 0.0, 2.0),
            "new",
        ));
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, cy, 12.0, 12.0, 1.5, 4.5),
            "join",
        ));
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, cy, 22.0, 22.0, 4.0, 4.0 + r.base_height),
            "join",
        ));
        if r.center_bore != "none" {
            let bd = if r.center_bore == "quarter-20" { 6.6 } else { 4.3 };
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx, cy, -OVERRUN],
                bd,
                4.0 + r.base_height + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &ColdShoeRequest, body: &str) -> Value {
    json!({
        "body": body,
        "kind": r.kind,
        "base_height_mm": round(r.base_height)
    })
}
