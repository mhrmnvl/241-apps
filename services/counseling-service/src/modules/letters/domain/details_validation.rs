use jiff::civil::{Date, Weekday};
use platform_core::error::AppError;

use crate::modules::letters::domain::details::LetterDetailsDto;
use crate::modules::letters::domain::{require_text, trim_opt};

fn indonesian_weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => "Senin",
        Weekday::Tuesday => "Selasa",
        Weekday::Wednesday => "Rabu",
        Weekday::Thursday => "Kamis",
        Weekday::Friday => "Jumat",
        Weekday::Saturday => "Sabtu",
        Weekday::Sunday => "Minggu",
    }
}

fn validate_commitments(items: Vec<String>) -> Result<Vec<String>, AppError> {
    if items.is_empty() || items.len() > 15 {
        return Err(AppError::bad_request(
            "Butir pernyataan harus berjumlah antara 1 sampai 15",
        ));
    }
    items
        .into_iter()
        .map(|item| require_text(&item, "Butir pernyataan", Some(300)))
        .collect()
}

pub(super) fn validate_summons_or_warning(
    details: LetterDetailsDto,
) -> Result<(LetterDetailsDto, Option<i16>), AppError> {
    match details {
        LetterDetailsDto::ParentSummons {
            meeting_date,
            meeting_day,
            meeting_time,
            meeting_place,
            purpose,
        } => {
            let day = trim_opt(meeting_day, "Hari pertemuan", 30)?
                .unwrap_or_else(|| indonesian_weekday(meeting_date).to_owned());
            Ok((
                LetterDetailsDto::ParentSummons {
                    meeting_date,
                    meeting_day: Some(day),
                    meeting_time: require_text(&meeting_time, "Waktu pertemuan", Some(50))?,
                    meeting_place: require_text(&meeting_place, "Tempat pertemuan", Some(200))?,
                    purpose: require_text(&purpose, "Keperluan panggilan", Some(500))?,
                },
                None,
            ))
        }
        LetterDetailsDto::WarningLetter {
            warning_level,
            ethics_article,
            ethics_description,
            escalation_note,
        } => {
            if !(1..=3).contains(&warning_level) {
                return Err(AppError::bad_request(
                    "Tingkat surat peringatan harus 1, 2, atau 3",
                ));
            }
            let dto = LetterDetailsDto::WarningLetter {
                warning_level,
                ethics_article: require_text(&ethics_article, "Pasal pelanggaran", Some(120))?,
                ethics_description: require_text(
                    &ethics_description,
                    "Deskripsi pelanggaran",
                    Some(1000),
                )?,
                escalation_note: trim_opt(escalation_note, "Catatan eskalasi", 500)?,
            };
            Ok((dto, Some(warning_level)))
        }
        other => Ok((other, None)),
    }
}

pub(super) fn validate_other_variants(
    details: LetterDetailsDto,
) -> Result<LetterDetailsDto, AppError> {
    match details {
        LetterDetailsDto::StatementLetter {
            ethics_article,
            ethics_description,
            commitments,
            consequence_note,
        } => Ok(LetterDetailsDto::StatementLetter {
            ethics_article: require_text(&ethics_article, "Pasal pelanggaran", Some(120))?,
            ethics_description: require_text(
                &ethics_description,
                "Deskripsi pelanggaran",
                Some(1000),
            )?,
            commitments: validate_commitments(commitments)?,
            consequence_note: trim_opt(consequence_note, "Catatan konsekuensi", 500)?,
        }),
        LetterDetailsDto::Dispensation {
            activity_name,
            start_date,
            end_date,
            start_time,
            end_time,
            reason,
            role_in_activity,
        } => {
            if end_date < start_date {
                return Err(AppError::bad_request(
                    "Tanggal selesai harus sama atau setelah tanggal mulai",
                ));
            }
            Ok(LetterDetailsDto::Dispensation {
                activity_name: require_text(&activity_name, "Nama kegiatan", Some(200))?,
                start_date,
                end_date,
                start_time: trim_opt(start_time, "Jam mulai", 20)?,
                end_time: trim_opt(end_time, "Jam selesai", 20)?,
                reason: require_text(&reason, "Alasan dispensasi", Some(500))?,
                role_in_activity: trim_opt(role_in_activity, "Peran dalam kegiatan", 150)?,
            })
        }
        other => validate_attendance_variant(other),
    }
}

fn validate_attendance_variant(details: LetterDetailsDto) -> Result<LetterDetailsDto, AppError> {
    match details {
        LetterDetailsDto::AttendanceNotice {
            period_label,
            academic_year_label,
            attendance_percent,
            sick_days,
            excused_days,
            absent_days,
        } => {
            if !(0..=100).contains(&attendance_percent) {
                return Err(AppError::bad_request(
                    "Persentase kehadiran harus antara 0 sampai 100",
                ));
            }
            if sick_days < 0 || excused_days < 0 || absent_days < 0 {
                return Err(AppError::bad_request(
                    "Jumlah hari ketidakhadiran tidak boleh negatif",
                ));
            }
            Ok(LetterDetailsDto::AttendanceNotice {
                period_label: require_text(&period_label, "Periode kehadiran", Some(100))?,
                academic_year_label: require_text(&academic_year_label, "Tahun ajaran", Some(50))?,
                attendance_percent,
                sick_days,
                excused_days,
                absent_days,
            })
        }
        other => Ok(other),
    }
}
