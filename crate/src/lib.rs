#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod arca_plate;
mod cold_shoe;
#[allow(dead_code)]
mod common;
mod host;
#[cfg(test)]
mod probe;
mod filter_case;
mod nato_rail;
mod rod_clamp;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{arca_plate, cold_shoe, filter_case, nato_rail, rod_clamp};

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        common::object(&params).map_err(from_plan)?;
        let result = match entry {
            "arca-plate" => run_arca(&params),
            "rod-clamp-15mm" => run_rod_clamp(&params),
            "cold-shoe-mount" => run_cold_shoe(&params),
            "nato-rail" => run_nato(&params),
            "lens-filter-case" => run_filter_case(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_arca(params: &Value) -> Result<String, PluginError> {
        let r = arca_plate::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&arca_plate::steps(&r, x), vec!["Arca-Swiss Plate".into()])?;
        Ok(arca_plate::reply(&r, first(&names)).to_string())
    }

    fn run_rod_clamp(params: &Value) -> Result<String, PluginError> {
        let r = rod_clamp::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&rod_clamp::steps(&r, x), vec!["15 mm Rod Clamp".into()])?;
        Ok(rod_clamp::reply(&r, first(&names)).to_string())
    }

    fn run_cold_shoe(params: &Value) -> Result<String, PluginError> {
        let r = cold_shoe::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&cold_shoe::steps(&r, x), vec!["Cold Shoe".into()])?;
        Ok(cold_shoe::reply(&r, first(&names)).to_string())
    }

    fn run_nato(params: &Value) -> Result<String, PluginError> {
        let r = nato_rail::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&nato_rail::steps(&r, x), vec!["NATO Rail".into()])?;
        Ok(nato_rail::reply(&r, first(&names)).to_string())
    }

    fn run_filter_case(params: &Value) -> Result<String, PluginError> {
        let r = filter_case::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&filter_case::steps(&r, x), vec!["Lens Filter Case".into()])?;
        Ok(filter_case::reply(&r, first(&names)).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{arca_plate, cold_shoe, filter_case, nato_rail, rod_clamp};

    #[test]
    fn all_camera_rig_entries_plan_valid_steps() {
        let a = arca_plate::request(&json!({})).unwrap();
        assert!(arca_plate::steps(&a, 0.0).len() >= 10);

        let r = rod_clamp::request(&json!({})).unwrap();
        assert_eq!(rod_clamp::steps(&r, 0.0).len(), 8);

        let c = cold_shoe::request(&json!({})).unwrap();
        assert_eq!(cold_shoe::steps(&c, 0.0).len(), 4);

        let n = nato_rail::request(&json!({})).unwrap();
        assert!(nato_rail::steps(&n, 0.0).len() >= 12);

        let f = filter_case::request(&json!({})).unwrap();
        assert_eq!(filter_case::steps(&f, 0.0).len(), 8);
    }

    #[test]
    fn rejects_short_arca_plate() {
        assert!(arca_plate::request(&json!({"length": 20.0})).is_err());
    }
}
