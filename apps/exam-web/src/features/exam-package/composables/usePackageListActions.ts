import { computed, ref, type Ref } from 'vue'
import { useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { buildPackageColumns } from '../components/packageColumns'
import { examPackageService } from '../services/examPackageService'
import { useExamPackageStore } from '../stores/examPackageStore'
import type { ExamPackageStatus, ExamPackageSummary } from '../types'

const EDITABLE: ExamPackageStatus[] = ['DRAFT', 'RETURNED', 'APPROVED']

export function usePackageListActions(
  refresh: () => Promise<void>,
  hideSubject?: Ref<boolean>,
) {
  const router = useRouter()
  const { hasPermission, user } = useAuthSession()
  const store = useExamPackageStore()

  const copying = ref(false)
  const createOpen = ref(false)
  const historyTarget = ref<ExamPackageSummary | null>(null)
  const renameTarget = ref<ExamPackageSummary | null>(null)
  const scheduleTarget = ref<ExamPackageSummary | null>(null)
  const submitTarget = ref<ExamPackageSummary | null>(null)
  const submitting = ref(false)
  const submitError = ref<string | null>(null)

  function openPackage(pkg: ExamPackageSummary) {
    void router.push(`/exam/packages/${pkg.id}`)
  }

  async function confirmSubmit() {
    const target = submitTarget.value
    if (target === null || submitting.value) return
    submitting.value = true
    const result = await examPackageService.submit(target.id)
    submitting.value = false
    if (result.success) {
      submitTarget.value = null
      await refresh()
      return
    }
    submitError.value = result.error
  }

  const columns = computed(() =>
    buildPackageColumns({
      subjectName: store.subjectName,
      gradeName: store.gradeName,
      hideSubject: hideSubject?.value ?? false,
      canDelete: (row) =>
        hasPermission('exam-packages.delete') &&
        (row.createdById === user.value?.id ||
          hasPermission('exam-questions.manage-all')),
      canCopy: hasPermission('exam-packages.create'),
      canRename: (row) =>
        hasPermission('exam-packages.update') &&
        EDITABLE.includes(row.status) &&
        (row.createdById === user.value?.id ||
          hasPermission('exam-questions.manage-all')),
      canSchedule: () => hasPermission('exam-schedules.create'),
      canSubmit: (row) =>
        hasPermission('exam-packages.update') &&
        (row.createdById === user.value?.id ||
          hasPermission('exam-questions.manage-all')),
      onSubmit: (pkg) => {
        submitError.value = null
        submitTarget.value = pkg
      },
      onOpen: openPackage,
      onHistory: (pkg) => {
        historyTarget.value = pkg
      },
      onRename: (pkg) => {
        renameTarget.value = pkg
      },
      onSchedule: (pkg) => {
        scheduleTarget.value = pkg
      },
      onCopy: async (pkg) => {
        if (copying.value) return
        copying.value = true
        const copy = await examPackageService.copyPackage(pkg.id)
        copying.value = false
        if (copy) await router.push(`/exam/packages/${copy.id}`)
      },
      onDelete: async (pkg, { closeAlert, setLoading }) => {
        setLoading(true)
        const done = await examPackageService.deletePackage(pkg.id)
        setLoading(false)
        if (done) {
          closeAlert()
          await refresh()
        }
      },
    }),
  )

  return {
    createOpen,
    historyTarget,
    renameTarget,
    scheduleTarget,
    submitTarget,
    submitting,
    submitError,
    columns,
    openPackage,
    confirmSubmit,
  }
}
