import type { ComputedRef, Ref } from 'vue'
import { toast } from 'vue-sonner'
import type {
  CorrespondenceSetting,
  CorrespondenceSigner,
} from '@/features/correspondence/settings/types'
import type {
  LetterCategoryWithSequence,
  LetterLayoutType,
  LetterTemplate,
} from '@/features/correspondence/templates/types'
import {
  applyPlaceholdersToEditorForm,
  applyTemplateToEditorForm,
  buildGeneralPlaceholderMap,
} from '../schemas/outgoingEditorHelpers'
import type {
  LookupContext,
  DirectoryEmployeePayload,
  DirectoryEmployeesTablePayload,
  DirectoryStudentPayload,
} from '../types'
import { letterHijriDate } from '../utils/hijriDate'
import {
  type OutgoingEditorSaveDeps,
  createOutgoingEditorSave,
} from './useOutgoingEditorSave'

export interface OutgoingEditorActionDeps extends OutgoingEditorSaveDeps {
  categories: ComputedRef<LetterCategoryWithSequence[]>
  templates: ComputedRef<LetterTemplate[]>
  signers: ComputedRef<CorrespondenceSigner[]>
  setting: Ref<CorrespondenceSetting | undefined>
  context: Ref<LookupContext | undefined>
  selectedSigner: ComputedRef<CorrespondenceSigner | null>
}

export function createOutgoingEditorActions(deps: OutgoingEditorActionDeps) {
  const { form } = deps

  function generalMap() {
    return buildGeneralPlaceholderMap(
      deps.context.value,
      deps.setting.value,
      deps.selectedSigner.value,
    )
  }

  function handleLetterDateChange(nextDate: string): void {
    form.letterDate = nextDate
    if (!form.hijriCustomized) {
      form.hijriDateText = letterHijriDate(nextDate)
    }
  }

  function handleHijriDateInput(val: string | number): void {
    form.hijriCustomized = true
    form.hijriDateText = String(val)
  }

  function handleCategoryChange(value: string): void {
    form.categoryId = value
    if (deps.isNewMode.value && form.templateId === 'NONE') {
      const selected = deps.categories.value.find((cat) => cat.id === value)
      if (selected) form.layoutType = selected.defaultLayout
    }
  }

  function handleTemplateChange(value: string): void {
    form.templateId = value
    if (value === 'NONE') return
    const tpl = deps.templates.value.find((item) => item.id === value)
    if (!tpl) return
    applyTemplateToEditorForm(form, tpl, deps.isCategoryLocked.value)
    applyPlaceholdersToEditorForm(form, generalMap())
  }

  function handleLayoutChange(value: LetterLayoutType): void {
    form.layoutType = value
  }

  function handleSignerChange(value: string): void {
    if (value === 'NONE') {
      form.signerId = null
      return
    }
    form.signerId = value
    const chosen = deps.signers.value.find((item) => item.id === value)
    if (chosen) {
      applyPlaceholdersToEditorForm(form, {
        nama_penandatangan: chosen.name,
        jabatan_penandatangan: chosen.title,
        nip_penandatangan: chosen.nip ?? '-',
      })
    }
  }

  function handleApplyStudent(payload: DirectoryStudentPayload): void {
    form.subjectEntityType = payload.entityType
    form.subjectEntityId = payload.entityId
    if (!form.recipientSummary.trim()) form.recipientSummary = payload.summary
    applyPlaceholdersToEditorForm(form, {
      ...generalMap(),
      ...payload.placeholders,
    })
    toast.success(`Data santri ${payload.placeholders.nama_siswa} diterapkan.`)
  }

  function handleApplyEmployee(payload: DirectoryEmployeePayload): void {
    form.subjectEntityType = payload.entityType
    form.subjectEntityId = payload.entityId
    if (!form.recipientSummary.trim()) form.recipientSummary = payload.summary
    applyPlaceholdersToEditorForm(form, {
      ...generalMap(),
      ...payload.placeholders,
    })
    toast.success(
      `Data pegawai ${payload.placeholders.nama_pegawai} diterapkan.`,
    )
  }

  function handleApplyEmployeesTable(
    payload: DirectoryEmployeesTablePayload,
  ): void {
    if (!form.recipientSummary.trim()) form.recipientSummary = payload.summary
    const hasAppendixToken = /\{\{\s*tabel_pegawai\s*\}\}/.test(
      form.appendixHtml,
    )
    const hasBodyToken =
      form.layoutType === 'FORMAL_LETTER' &&
      /\{\{\s*tabel_pegawai\s*\}\}/.test(form.bodyHtml)

    if (hasAppendixToken || hasBodyToken) {
      applyPlaceholdersToEditorForm(form, generalMap(), {
        tabel_pegawai: payload.tableHtml,
      })
    } else if (form.hasAppendix || form.layoutType === 'DECREE') {
      form.hasAppendix = true
      const base = form.appendixHtml === '<p></p>' ? '' : form.appendixHtml
      form.appendixHtml = `${base}${payload.tableHtml}`
    } else {
      form.bodyHtml = `${form.bodyHtml}${payload.tableHtml}`
    }
    toast.success(`Tabel ${payload.rows.length} pegawai disisipkan.`)
  }

  return {
    ...createOutgoingEditorSave(deps),
    handleLetterDateChange,
    handleHijriDateInput,
    handleCategoryChange,
    handleTemplateChange,
    handleLayoutChange,
    handleSignerChange,
    handleApplyStudent,
    handleApplyEmployee,
    handleApplyEmployeesTable,
  }
}
