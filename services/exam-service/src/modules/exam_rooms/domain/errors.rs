use crate::error::ExamError;

pub fn map_pg_conflict(err: sqlx::Error) -> ExamError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.code().as_deref() == Some("23505") {
            let constraint = db_err.constraint().unwrap_or_default();
            if constraint.contains("_code") {
                return ExamError::conflict(
                    "DUPLICATE_ROOM_CODE",
                    "Kode ruangan sudah dipakai di kegiatan ini",
                );
            }
            if constraint.contains("seat_number") {
                return ExamError::conflict(
                    "SEAT_ALREADY_TAKEN",
                    "Nomor kursi sudah terpakai di ruangan ini",
                );
            }
            if constraint.contains("student_id") {
                return ExamError::conflict(
                    "SEAT_ALREADY_TAKEN",
                    "Siswa sudah menempati kursi di kegiatan ini",
                );
            }
            return ExamError::conflict(
                "EXAM_ROOM_CONFLICT",
                "Data ruangan ujian bentrok dengan baris yang sudah ada",
            );
        }
        if db_err.code().as_deref() == Some("23503") {
            let constraint = db_err.constraint().unwrap_or_default();
            if constraint.contains("event_id") {
                return ExamError::not_found("Kegiatan ujian tidak ditemukan");
            }
            if constraint.contains("room_id") {
                return ExamError::not_found("Ruangan ujian tidak ditemukan");
            }
        }
    }
    ExamError::from(err)
}
