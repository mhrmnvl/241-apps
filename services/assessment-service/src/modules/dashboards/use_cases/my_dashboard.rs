use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::today_context;
use super::super::dtos::{DashboardSemesterDto, DashboardTodayDto, MyDashboardDto};
use super::{my_employee, my_student};
use crate::state::AssessmentState;

pub(crate) async fn get_my_dashboard(
    state: &AssessmentState,
    user_id: Uuid,
) -> Result<MyDashboardDto, AppError> {
    let (student_id, employee_id, active_semester, setting) = tokio::try_join!(
        state.students.find_student_id_by_user_id(user_id),
        state.employee.find_employee_id_by_user_id(user_id),
        state.academic.find_active_semester(),
        state.academic.find_setting(),
    )?;
    let holidays = setting
        .as_ref()
        .map_or(&[][..], |s| s.weekly_holidays.as_slice());
    let today = today_context(Timestamp::now(), &state.tz, holidays);
    let semester_id = active_semester.as_ref().map(|s| s.id);
    let (student, employee) = tokio::try_join!(
        my_student::load_student_half(state, student_id, semester_id, today.schedule_day),
        my_employee::load_employee_half(state, employee_id, semester_id, today.schedule_day),
    )?;
    let semester = active_semester.map(|sem| DashboardSemesterDto {
        id: sem.id,
        name: sem.type_name.unwrap_or_default(),
        academic_year_name: sem.academic_year_name,
    });
    Ok(MyDashboardDto {
        semester,
        today: DashboardTodayDto {
            date: today.date,
            is_weekly_holiday: today.is_weekly_holiday,
        },
        student,
        employee,
    })
}
