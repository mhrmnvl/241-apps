use serde_json::{Map, Value, json};

const ID: &str = "7d1f3a52-7a0c-4a86-9f0e-0c6f1a2b3c4d";
const MAX_DEPTH: usize = 12;

pub(super) fn resolve<'a>(contract: &'a Value, schema: &'a Value) -> &'a Value {
    let mut schema = schema;
    while let Some(reference) = schema["$ref"].as_str() {
        let name = reference.rsplit('/').next().unwrap_or_default();
        schema = &contract["components"]["schemas"][name];
    }
    let choices = schema["oneOf"].as_array().or(schema["anyOf"].as_array());
    match choices.and_then(|all| all.iter().find(|choice| choice["type"] != "null")) {
        Some(chosen) => resolve(contract, chosen),
        None => schema,
    }
}

fn kind(schema: &Value) -> &str {
    schema["type"]
        .as_str()
        .or_else(|| {
            let kinds = schema["type"].as_array()?;
            kinds
                .iter()
                .filter_map(Value::as_str)
                .find(|kind| *kind != "null")
        })
        .unwrap_or("object")
}

fn longest_enum(contract: &Value, schema: &Value) -> usize {
    let Some(fields) = schema["properties"].as_object() else {
        return schema["enum"].as_array().map_or(1, Vec::len);
    };
    fields
        .values()
        .filter_map(|field| resolve(contract, field)["enum"].as_array())
        .map(Vec::len)
        .max()
        .unwrap_or(1)
}

fn text(schema: &Value) -> Value {
    match schema["format"].as_str() {
        Some("date") => json!("2026-07-13"),
        Some("date-time") => json!("2026-07-13T07:15:00Z"),
        _ => json!(ID),
    }
}

fn object(contract: &Value, schema: &Value, row: usize, depth: usize) -> Value {
    let mut fields = Map::new();
    for part in schema["allOf"].as_array().into_iter().flatten() {
        if let Value::Object(more) = example(contract, resolve(contract, part), row, depth + 1) {
            fields.extend(more);
        }
    }
    for (name, field) in schema["properties"].as_object().into_iter().flatten() {
        let value = example(contract, resolve(contract, field), row, depth + 1);
        fields.insert(name.clone(), value);
    }
    Value::Object(fields)
}

pub(super) fn example(contract: &Value, schema: &Value, row: usize, depth: usize) -> Value {
    if depth > MAX_DEPTH {
        return Value::Null;
    }
    if let Some(values) = schema["enum"].as_array() {
        return values[row % values.len()].clone();
    }
    match kind(schema) {
        "string" => text(schema),
        "integer" => json!(1),
        "number" => json!(1.5),
        "boolean" => json!(true),
        "array" => {
            let items = resolve(contract, &schema["items"]);
            (0..longest_enum(contract, items))
                .map(|row| example(contract, items, row, depth + 1))
                .collect()
        }
        _ => object(contract, schema, row, depth),
    }
}

pub(super) fn input_problems(contract: &Value, schema: &Value, sent: &Value) -> Vec<String> {
    let schema = resolve(contract, schema);
    if let Some(rows) = sent.as_array() {
        let items = &schema["items"];
        return rows
            .iter()
            .flat_map(|row| input_problems(contract, items, row))
            .collect();
    }
    let (Some(sent), Some(known)) = (sent.as_object(), schema["properties"].as_object()) else {
        return Vec::new();
    };
    let missing = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|name| !sent.contains_key(*name))
        .map(|name| format!("missing field {name}"));
    let mut problems: Vec<String> = missing.collect();
    for (name, value) in sent {
        match known.get(name) {
            Some(field) => problems.extend(input_problems(contract, field, value)),
            None => problems.push(format!("unknown field {name}")),
        }
    }
    problems
}
