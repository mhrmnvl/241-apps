use serde_json::{Value, json};
use service_clients::academic::SchoolAcademicSnapshot;

fn older_answer() -> Value {
    json!({
        "academicYear": null, "curricula": [], "primaryCurriculumName": null,
        "classroomCount": 0, "classrooms": [], "subjectCount": 0,
        "grades": [], "extracurriculars": []
    })
}

#[test]
fn an_answer_without_the_lists_for_the_site_stays_readable() -> Result<(), serde_json::Error> {
    let older: SchoolAcademicSnapshot = serde_json::from_value(older_answer())?;
    assert_eq!(older.achievements, []);
    assert_eq!(older.timetable, []);
    assert_eq!(older.calendar, []);
    Ok(())
}

#[test]
fn the_lists_for_the_site_go_on_as_the_academic_app_sent_them() -> Result<(), serde_json::Error> {
    let mut answer = older_answer();
    answer["achievements"] = json!([
        { "name": "Futsal Cup", "fieldName": "Olahraga", "levelName": "Kabupaten",
          "rank": "Juara 1", "achievedOn": "2026-10-02" },
        { "name": "Lomba Pidato", "fieldName": null, "levelName": null,
          "rank": null, "achievedOn": null }
    ]);
    answer["timetable"] = json!([{ "classroomName": "VII-A", "days": [
        { "day": "SATURDAY", "slots": [
            { "order": 1, "startTime": "07:00", "endTime": "07:40",
              "name": "Fikih", "isLesson": true }
        ] }
    ] }]);
    answer["calendar"] = json!([
        { "title": "Pembagian Rapor", "typeName": "Kegiatan", "startDate": "2026-12-19",
          "endDate": "2026-12-19", "startTime": "08:00", "endTime": "11:00" }
    ]);
    let read: SchoolAcademicSnapshot = serde_json::from_value(answer.clone())?;
    assert_eq!(serde_json::to_value(read)?, answer);
    Ok(())
}
