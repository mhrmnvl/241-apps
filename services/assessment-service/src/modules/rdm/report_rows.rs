use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::gateway::{RdmClassWeights, RdmReportRow, RdmRows};
pub use super::report_rows_types::{
    PhpRecord, RdmComponent, RdmElectiveStudent, RdmGradesReply, RdmStoredReport, RdmStudent,
};
use crate::shared::grading::round_half_up;

fn parse_js_int(raw: &str) -> i32 {
    let trimmed = raw.trim_start();
    let mut end = 0;
    for (idx, ch) in trimmed.char_indices() {
        if idx == 0 && (ch == '-' || ch == '+') {
            end = ch.len_utf8();
        } else if ch.is_ascii_digit() {
            end = idx + ch.len_utf8();
        } else {
            break;
        }
    }
    trimmed[..end].parse::<i32>().unwrap_or(0)
}

fn stored_score_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn value_to_js_int(value: &Value) -> i32 {
    match value {
        Value::String(s) => parse_js_int(s),
        Value::Number(n) => n
            .as_i64()
            .and_then(|v| i32::try_from(v).ok())
            .unwrap_or_else(|| n.as_f64().map_or(0, round_half_up)),
        _ => 0,
    }
}

fn description_prefix(predicate: i32) -> &'static str {
    match predicate {
        3 => "Menunjukkan penguasaan yang sangat baik dalam ",
        1 => "Menunjukkan penguasaan yang cukup baik dalam ",
        _ => "Menunjukkan penguasaan yang baik dalam ",
    }
}

struct ComponentEval {
    daily: i32,
    best: i32,
    best_material: String,
    low: i32,
    low_material: String,
}

fn evaluate_components(
    components: &[RdmComponent],
    own_scores: Option<&HashMap<String, Value>>,
    own_predicates: Option<&HashMap<String, Value>>,
) -> ComponentEval {
    let (mut best, mut best_score, mut best_material) = (0_i32, 0_i32, String::new());
    let (mut low, mut low_material, mut daily) = (100_i32, String::new(), 0_i32);
    if let Some(own) = own_scores {
        let mut total = 0_i32;
        for component in components {
            let key = &component.komponennilai_id;
            let material = component.komponennilai_materi.as_deref().unwrap_or("");
            let (comp_score, pred) = match own.get(key) {
                Some(raw) => (
                    value_to_js_int(raw),
                    Some(
                        own_predicates
                            .and_then(|m| m.get(key))
                            .map_or(0, value_to_js_int),
                    ),
                ),
                None => (0, None),
            };
            let pred_val = pred.unwrap_or(0);
            if pred_val >= best && comp_score > best_score {
                best = pred_val;
                best_score = comp_score;
                material.clone_into(&mut best_material);
            }
            if pred == Some(0) && comp_score < low {
                low = comp_score;
                material.clone_into(&mut low_material);
            }
            total += comp_score;
        }
        if !components.is_empty() {
            #[expect(clippy::cast_precision_loss, reason = "small component count")]
            let count = components.len() as f64;
            daily = round_half_up(f64::from(total) / count);
        }
    }
    ComponentEval {
        daily,
        best,
        best_material,
        low,
        low_material,
    }
}

fn compute_student_row(
    student: &RdmStudent,
    components: &[RdmComponent],
    scores: &HashMap<String, PhpRecord<Value>>,
    predicates: &HashMap<String, PhpRecord<Value>>,
    sas: &HashMap<String, Value>,
    stored: &HashMap<String, RdmStoredReport>,
    weights: RdmClassWeights,
) -> RdmReportRow {
    let id = &student.siswa_id;
    let nis = student.siswa_nis.clone().unwrap_or_default();
    let nisn = student.siswa_nisn.clone().unwrap_or_default();
    if let Some(saved) = stored.get(id) {
        return RdmReportRow {
            student_id: id.clone(),
            nis,
            nisn,
            score: stored_score_string(&saved.rapor_nilai),
            predicate: saved.rapor_predikat.clone().unwrap_or_default(),
            description: saved.rapor_deskripsi.clone().unwrap_or_default(),
            guidance_description: saved.rapor_deskmin.clone().unwrap_or_default(),
        };
    }
    let final_score = sas.get(id).map_or(0, value_to_js_int);
    let eval = evaluate_components(
        components,
        scores.get(id).map(|m| &m.0),
        predicates.get(id).map(|m| &m.0),
    );
    let w_total = weights.summative + weights.final_weight;
    let score = if eval.daily + final_score > 0 && w_total > 0.0 {
        round_half_up(
            (f64::from(eval.daily) * weights.summative
                + f64::from(final_score) * weights.final_weight)
                / w_total,
        )
    } else {
        0
    };
    RdmReportRow {
        student_id: id.clone(),
        nis,
        nisn,
        score: score.to_string(),
        predicate: String::new(),
        description: if eval.best > 0 {
            format!("{}{}", description_prefix(eval.best), eval.best_material)
        } else {
            String::new()
        },
        guidance_description: if eval.low != 100 && !eval.low_material.is_empty() {
            format!("Perlu bimbingan dalam {}", eval.low_material)
        } else {
            String::new()
        },
    }
}

pub fn compute_rdm_report_rows(
    students: &[RdmStudent],
    reply: &RdmGradesReply,
    weights: RdmClassWeights,
    elective: bool,
) -> RdmRows {
    let (empty_nested, empty_val, empty_stored) = (HashMap::new(), HashMap::new(), HashMap::new());
    let scores = reply.datanilai.as_ref().map_or(&empty_nested, |m| &m.0);
    let predicates = reply.datapredikat.as_ref().map_or(&empty_nested, |m| &m.0);
    let sas = reply.datapas.as_ref().map_or(&empty_val, |m| &m.0);
    let stored = reply.datarapor.as_ref().map_or(&empty_stored, |m| &m.0);
    let components = reply.komponen.as_deref().unwrap_or(&[]);
    let chosen: HashSet<&str> = reply
        .siswapilihan
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .map(|s| s.siswa_id.as_str())
        .collect();
    let rows = students
        .iter()
        .filter(|student| !elective || chosen.contains(student.siswa_id.as_str()))
        .map(|student| {
            compute_student_row(
                student, components, scores, predicates, sas, stored, weights,
            )
        })
        .collect();
    RdmRows {
        rows,
        sent: !stored.is_empty(),
        weights,
    }
}
