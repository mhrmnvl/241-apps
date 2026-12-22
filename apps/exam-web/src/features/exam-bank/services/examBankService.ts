import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { subjectApi } from '@/features/lookup/subject'
import { loadAssignments } from '@/features/lookup/teaching-assignment'
import { messageOf } from '@/features/exam-shared/messageOf'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examBankApi } from '../api/examBankApi'
import { useExamBankStore } from '../stores/examBankStore'
import type {
  ImportPreview,
  ImportResult,
  NamedOption,
  TemplateFormat,
  TemplateOptions,
} from '../types'

export const examBankService = {
  async loadReferences() {
    const store = useExamBankStore()
    try {
      const response = await examBankApi.getScope()
      store.scope = response ?? { all: false, pairs: [] }
      if (store.scope.all) {
        const [subjects, grades] = await Promise.all([
          fetchAllPages((page, limit) =>
            subjectApi.getSubjects({ page, limit }),
          ),
          fetchAllPages((page, limit) =>
            examBankApi.getGrades({ page, limit }),
          ),
        ])
        store.subjects = subjects
        store.grades = grades
      }
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat mapel dan tingkat.')
    }
  },

  async loadTeachers(subjectId: string): Promise<NamedOption[]> {
    try {
      const { rows } = await loadAssignments({ subjectId })
      const teachers = new Map<string, string>()
      for (const row of rows) {
        teachers.set(row.employeeId, row.employee?.user?.profile?.name ?? '-')
      }
      return [...teachers]
        .map(([id, name]) => ({ id, name }))
        .sort((a, b) => a.name.localeCompare(b.name, 'id'))
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat daftar guru.')
      return []
    }
  },

  async downloadTemplate(
    format: TemplateFormat,
    options?: TemplateOptions,
  ): Promise<void> {
    try {
      const response = await examBankApi.downloadTemplate(format, options)
      const url = URL.createObjectURL(response)
      const link = document.createElement('a')
      link.href = url
      link.download =
        options?.layout === 'vertical'
          ? 'template-soal-vertikal.docx'
          : `template-soal.${format}`
      link.click()
      URL.revokeObjectURL(url)
    } catch (err: unknown) {
      notifyError(err, 'Gagal mengunduh template.')
    }
  },

  async previewImport(input: {
    file: File
    packageId: string
  }): Promise<
    { success: true; data: ImportPreview } | { success: false; error: string }
  > {
    try {
      const response = await examBankApi.previewImport(input)
      return { success: true, data: response }
    } catch (err: unknown) {
      return {
        success: false,
        error: messageOf(err, 'Gagal membaca berkas soal.'),
      }
    }
  },

  async importQuestions(input: {
    file: File
    packageId: string
    confirmDuplicates?: boolean
  }): Promise<
    { success: true; data: ImportResult } | { success: false; error: string }
  > {
    try {
      const response = await examBankApi.importQuestions({
        file: input.file,
        packageId: input.packageId,
        confirmDuplicates: input.confirmDuplicates ? true : undefined,
      })
      return { success: true, data: response }
    } catch (err: unknown) {
      return {
        success: false,
        error: messageOf(err, 'Gagal mengimpor soal.'),
      }
    }
  },
}
