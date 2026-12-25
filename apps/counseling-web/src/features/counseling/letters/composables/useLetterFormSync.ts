import type { FormValue } from '@mts241alikhlash/ui/form'
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { weekdayOrEmpty } from '@/shared/format'
import { watch } from 'vue'
import type { Ref } from 'vue'
import type { CaseDetail } from '@/features/counseling/cases/types'
import type { IncidentDetail } from '@/features/counseling/incidents/types'
import type { LetterSettings } from '@/features/counseling/letter-settings/types'
import type {
  SemesterRef,
  StudentContext,
} from '@/features/counseling/references/types'
import { fromLetterDetailToFormValues } from '../schemas/letterFormMappers'
import type { LetterFormValues } from '../schemas/letterSchema'
import type { ActivityDetail, LetterDetail, LetterType } from '../types'
import { getLetterTemplateDefaults } from '../utils/letterTemplates'

interface SyncDeps {
  today: string
  isEditing: Ref<boolean>
  values: LetterFormValues
  setFieldValue: (name: string, value: FormValue) => void
  resetForm: (state?: { values?: Partial<LetterFormValues> }) => void
  detail: Ref<LetterDetail | null>
  settings: Ref<LetterSettings | null>
  semesters: Ref<SemesterRef[]>
  studentContext: Ref<StudentContext | null>
  prefillIncident: Ref<IncidentDetail | null>
  prefillCase: Ref<CaseDetail | null>
  prefillActivity: Ref<ActivityDetail | null>
}

export function useLetterFormSync(deps: SyncDeps) {
  function applyLetterTypeDefaults(next: LetterType) {
    const tpl = getLetterTemplateDefaults(next)
    deps.setFieldValue('subject', tpl.subject)
    deps.setFieldValue('attachmentLabel', tpl.attachmentLabel)
    deps.setFieldValue('bodyText', tpl.bodyText)
    deps.setFieldValue('commitments', tpl.commitments)
    deps.setFieldValue('includeStudentSignature', next === 'STATEMENT_LETTER')
    deps.setFieldValue('includeParentSignature', next === 'STATEMENT_LETTER')
  }

  watch(
    deps.detail,
    (next) => {
      if (next && deps.isEditing.value) {
        deps.resetForm({
          values: fromLetterDetailToFormValues(next, deps.today),
        })
      }
    },
    { immediate: true },
  )

  watch(
    deps.settings,
    (next) => {
      if (!deps.isEditing.value && next && !deps.values.city.trim()) {
        deps.setFieldValue('city', next.defaultCity)
      }
    },
    { immediate: true },
  )

  watch(
    deps.semesters,
    (list) => {
      if (deps.isEditing.value || deps.values.academicYearLabel.trim()) return
      const active = findActive(list)
      if (active?.academicYearName) {
        deps.setFieldValue('academicYearLabel', active.academicYearName)
      }
    },
    { immediate: true },
  )

  watch(
    deps.studentContext,
    (ctx) => {
      if (deps.isEditing.value || !ctx) return
      const parent = ctx.fatherName || ctx.motherName || ctx.guardianName || ''
      if (parent && !deps.values.parentName.trim()) {
        deps.setFieldValue('parentName', parent)
      }
      if (
        !deps.values.recipientName.trim() &&
        deps.values.letterType !== 'DISPENSATION'
      ) {
        deps.setFieldValue(
          'recipientName',
          parent || `Orang Tua/Wali ${ctx.fullName}`,
        )
      }
    },
    { immediate: true },
  )

  watch(
    deps.prefillIncident,
    (inc) => {
      if (deps.isEditing.value || !inc) return
      if (!deps.values.studentId.trim()) {
        deps.setFieldValue('studentId', inc.studentId)
      }
      if (!deps.values.ethicsArticle.trim() && inc.ethicsRuleArticle) {
        deps.setFieldValue('ethicsArticle', inc.ethicsRuleArticle)
      }
      if (!deps.values.ethicsDescription.trim()) {
        deps.setFieldValue('ethicsDescription', inc.summary)
      }
    },
    { immediate: true },
  )

  watch(
    deps.prefillCase,
    (c) => {
      if (deps.isEditing.value || !c) return
      if (!deps.values.studentId.trim()) {
        deps.setFieldValue('studentId', c.studentId)
      }
    },
    { immediate: true },
  )

  watch(
    deps.prefillActivity,
    (act) => {
      if (deps.isEditing.value || !act || deps.values.activityName.trim()) {
        return
      }
      applyLetterTypeDefaults('DISPENSATION')
      deps.setFieldValue('letterType', 'DISPENSATION')
      deps.setFieldValue('activityName', act.title)
      deps.setFieldValue('startDate', act.startDate)
      deps.setFieldValue('endDate', act.endDate)
      deps.setFieldValue('subject', `Dispensasi Kegiatan ${act.title}`)
    },
    { immediate: true },
  )

  watch(
    () => deps.values.meetingDate,
    (next) => {
      const nextDay = weekdayOrEmpty(next)
      if (deps.values.meetingDay !== nextDay) {
        deps.setFieldValue('meetingDay', nextDay)
      }
    },
  )

  return { applyLetterTypeDefaults }
}
