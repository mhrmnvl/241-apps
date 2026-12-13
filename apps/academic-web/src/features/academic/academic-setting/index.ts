export { academicSettingApi } from './api/academicSettingApi'
export {
  ACADEMIC_SETTING_QUERY_KEY,
  useAcademicSetting,
} from './composables/useAcademicSetting'
export { default as PassingScoreSection } from './components/PassingScoreSection.vue'
export { default as SchoolIdentitySection } from './components/SchoolIdentitySection.vue'
export { default as WeeklyHolidaysSection } from './components/WeeklyHolidaysSection.vue'
export { academicSettingRoutes } from './routes'
export {
  FALLBACK_PASSING_SCORE,
  PASSING_SCORE_MAX,
  PASSING_SCORE_MIN,
} from './constants/passing-score'
export {
  DEFAULT_WEEKLY_HOLIDAY,
  WEEKDAYS,
  formatWeeklyHolidays,
  isWeeklyHoliday,
} from './constants/weekdays'
export type { AcademicSetting, AcademicSettingSavePayload } from './types'
