use platform_core::error::AppError;
use rust_xlsxwriter::{Format, Workbook, Worksheet, XlsxError};

use crate::modules::question_imports::templates::{
    QUESTION_HEADERS, TEMPLATE_IDENTITY, TEMPLATE_NOTES, TEMPLATE_QUESTIONS,
};

fn map_xlsx_err(err: &XlsxError) -> AppError {
    AppError::internal(format!("xlsx template error: {err}"))
}

fn write_identity_sheet(ws: &mut Worksheet) -> Result<(), XlsxError> {
    ws.set_name("Identitas")?;
    for (idx, (label, value)) in TEMPLATE_IDENTITY.iter().enumerate() {
        let row = u32::try_from(idx).unwrap_or(0);
        ws.write_string(row, 0, *label)?;
        if idx == 0 {
            ws.write_number(row, 1, 2.0)?;
        } else {
            ws.write_string(row, 1, *value)?;
        }
    }
    ws.set_column_width(0, 18.0)?;
    ws.set_column_width(1, 40.0)?;
    Ok(())
}

fn write_questions_sheet(ws: &mut Worksheet) -> Result<(), XlsxError> {
    ws.set_name("Soal")?;
    let bold = Format::new().set_bold();
    for (col_idx, header) in QUESTION_HEADERS.iter().enumerate() {
        let col = u16::try_from(col_idx).unwrap_or(0);
        ws.write_string_with_format(0, col, *header, &bold)?;
    }
    for (idx, q) in TEMPLATE_QUESTIONS.iter().enumerate() {
        let row = u32::try_from(idx + 1).unwrap_or(1);
        ws.write_number(row, 0, f64::from(q.no))?;
        ws.write_string(row, 1, q.kind)?;
        ws.write_string(row, 2, q.question)?;
        for (c_idx, choice) in q.choices.iter().enumerate() {
            if let Some(val) = choice {
                let col = u16::try_from(3 + c_idx).unwrap_or(3);
                ws.write_string(row, col, *val)?;
            }
        }
        ws.write_string(row, 8, q.answer_key)?;
        if let Some(harakat) = q.ignore_harakat {
            ws.write_string(row, 9, harakat)?;
        }
        ws.write_number(row, 10, q.points)?;
    }
    ws.set_column_width(2, 48.0)?;
    Ok(())
}

fn write_notes_sheet(ws: &mut Worksheet) -> Result<(), XlsxError> {
    ws.set_name("Petunjuk")?;
    for (idx, line) in TEMPLATE_NOTES.iter().enumerate() {
        let row = u32::try_from(idx).unwrap_or(0);
        ws.write_string(row, 0, *line)?;
    }
    ws.set_column_width(0, 110.0)?;
    Ok(())
}

pub(crate) fn build_xlsx_template() -> Result<Vec<u8>, AppError> {
    let mut wb = Workbook::new();
    write_identity_sheet(wb.add_worksheet()).map_err(|e| map_xlsx_err(&e))?;
    write_questions_sheet(wb.add_worksheet()).map_err(|e| map_xlsx_err(&e))?;
    write_notes_sheet(wb.add_worksheet()).map_err(|e| map_xlsx_err(&e))?;
    wb.save_to_buffer().map_err(|e| map_xlsx_err(&e))
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use calamine::{Reader, Xlsx};

    use super::*;
    use crate::modules::question_imports::xlsx_guard::prepare_xlsx;
    use crate::modules::question_imports::xlsx_parser::parse_excel_sheet;
    use crate::modules::questions::QuestionType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn builds_xlsx_template_and_round_trips_through_guard_and_parser() -> TestResult {
        let bytes = build_xlsx_template()?;
        let book: Xlsx<_> = Xlsx::new(Cursor::new(&bytes))?;
        assert_eq!(book.sheet_names(), vec!["Identitas", "Soal", "Petunjuk"]);

        let prepared = prepare_xlsx(&bytes)?;
        let sheet = parse_excel_sheet(&prepared)?;
        assert_eq!(sheet.identity.version, Some(2));
        assert_eq!(sheet.errors, []);
        assert_eq!(
            sheet
                .questions
                .iter()
                .map(|q| q.question_type)
                .collect::<Vec<_>>(),
            vec![
                QuestionType::MultipleChoice,
                QuestionType::MultipleResponse,
                QuestionType::TrueFalse,
                QuestionType::ShortAnswer,
                QuestionType::Essay,
            ]
        );
        Ok(())
    }
}
