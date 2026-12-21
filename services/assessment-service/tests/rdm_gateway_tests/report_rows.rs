use std::collections::HashSet;

use assessment_service::modules::rdm::gateway::RdmClassWeights;
use assessment_service::modules::rdm::report_rows::{
    RdmGradesReply, RdmStudent, compute_rdm_report_rows,
};

use serde_json::json;

use crate::helpers::{TestResult, fixture};

#[test]
fn compute_report_rows_handles_php_empty_arrays_sent_and_electives() -> TestResult {
    let students_wrap: serde_json::Value = serde_json::from_str(&fixture("class-students.json"))?;
    let students: Vec<RdmStudent> = serde_json::from_value(students_wrap["data"].clone())?;
    let unsent: RdmGradesReply = serde_json::from_str(&fixture("grades-unsent.json"))?;
    let weights = RdmClassWeights {
        summative: 60.0,
        final_weight: 40.0,
    };
    let out = compute_rdm_report_rows(&students, &unsent, weights, false);
    assert!(!out.sent);
    assert_eq!(out.rows.len(), 2);
    assert_eq!(
        (out.rows[0].score.as_str(), out.rows[1].score.as_str()),
        ("82", "69")
    );
    assert_eq!(
        out.rows[0].description,
        "Menunjukkan penguasaan yang sangat baik dalam Literasi Digital"
    );
    assert_eq!(
        out.rows[1].guidance_description,
        "Perlu bimbingan dalam Literasi Digital"
    );
    let sent: RdmGradesReply = serde_json::from_str(&fixture("grades-sent.json"))?;
    let out_sent = compute_rdm_report_rows(&students, &sent, weights, false);
    assert!(out_sent.sent);
    assert_eq!(out_sent.rows[0].score, "82");
    let php_empty: RdmGradesReply = serde_json::from_value(json!({
        "komponen": [],
        "datanilai": [],
        "datapredikat": [],
        "datapas": [],
        "datarapor": [],
        "siswapilihan": [{ "siswa_id": "c2lzd2EtMg==" }]
    }))?;
    let elective = compute_rdm_report_rows(&students, &php_empty, weights, true);
    let ids: HashSet<&str> = elective
        .rows
        .iter()
        .map(|r| r.student_id.as_str())
        .collect();
    assert_eq!(ids, HashSet::from(["c2lzd2EtMg=="]));
    assert_eq!(elective.rows[0].score, "0");
    Ok(())
}
