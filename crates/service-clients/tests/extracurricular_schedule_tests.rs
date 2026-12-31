use serde_json::json;
use service_clients::academic::SchoolAcademicExtracurricularSnapshot;

#[test]
fn an_answer_without_schedules_stays_readable() -> Result<(), serde_json::Error> {
    let mut answer = json!({ "id": uuid::Uuid::nil(), "name": "Futsal" });
    let older: SchoolAcademicExtracurricularSnapshot = serde_json::from_value(answer.clone())?;
    assert_eq!(older.schedules, []);

    answer["schedules"] = json!([{ "dayOfWeek": 6, "startTime": "08:00", "endTime": "10:00" }]);
    let newer: SchoolAcademicExtracurricularSnapshot = serde_json::from_value(answer)?;
    let read = &newer.schedules[0];
    assert_eq!((read.day_of_week, read.start_time.as_str()), (6, "08:00"));
    assert_eq!((read.end_time.as_str(), &read.place), ("10:00", &None));
    Ok(())
}
