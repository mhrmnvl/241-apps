import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import * as z from 'zod'
import { toast } from 'vue-sonner'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { examActivityApi } from '../api/examActivityApi'
import {
  ACTIVITY_STATUSES,
  type ActivityStatus,
  type ExamActivityRecord,
} from '../types'

const MINUTE_MS = 60_000

const formSchema = toTypedSchema(
  z.object({
    status: z.enum(ACTIVITY_STATUSES, { error: 'Status wajib dipilih' }),
  }),
)

const endedAndOpen = (item: ExamActivityRecord | null): boolean =>
  item !== null &&
  item.status !== 'CLOSED' &&
  Date.now() >= new Date(item.endsAt).getTime()

export function useActivityStatusDialog(
  open: () => boolean,
  activity: () => ExamActivityRecord | null,
  presetStatus: () => ActivityStatus | undefined,
  onSaved: () => void,
) {
  const initialStatus = (item: ExamActivityRecord | null): ActivityStatus =>
    endedAndOpen(item) ? 'CLOSED' : (presetStatus() ?? item?.status ?? 'DRAFT')

  const { handleSubmit, isSubmitting, values, resetForm } = useForm({
    validationSchema: formSchema,
    initialValues: { status: initialStatus(activity()) },
  })

  const saveError = ref<string | null>(null)

  watch(
    () => [open(), activity()?.id] as const,
    () => {
      saveError.value = null
      resetForm({ values: { status: initialStatus(activity()) } })
    },
  )

  const isOffline = computed(() => activity()?.deliveryMode === 'OFFLINE')
  const needsPackage = computed(
    () => !isOffline.value && activity()?.packageId === null,
  )
  const sharesWithoutPackage = computed(
    () => needsPackage.value && values.status === 'SCHEDULED',
  )

  const windowState = computed<'before' | 'during' | 'after'>(() => {
    const item = activity()
    if (item === null) return 'during'
    const now = Date.now()
    if (now < new Date(item.startsAt).getTime()) return 'before'
    return now >= new Date(item.endsAt).getTime() ? 'after' : 'during'
  })

  const stopsRunning = computed(
    () =>
      activity()?.status === 'ACTIVE' &&
      values.status !== undefined &&
      values.status !== 'ACTIVE',
  )
  const opensBefore = computed(
    () =>
      !isOffline.value &&
      values.status === 'ACTIVE' &&
      windowState.value === 'before',
  )
  const opensAfter = computed(
    () =>
      !isOffline.value &&
      values.status !== 'CLOSED' &&
      windowState.value === 'after',
  )

  const autoWarning = computed(() => {
    const item = activity()
    if (!item?.autoStatus) return null
    const now = Date.now()
    const startsAt = new Date(item.startsAt).getTime()
    const endsAt = new Date(item.endsAt).getTime()
    const closeAt = endsAt + item.policy.autoCloseGraceMinutes * MINUTE_MS
    if (now >= closeAt && values.status === 'ACTIVE') {
      return 'Status otomatis aktif: kegiatan akan ditutup otomatis setelah tidak ada siswa yang masih mengerjakan.'
    }
    if (now >= closeAt && values.status === 'SCHEDULED') {
      return 'Status otomatis aktif: kegiatan akan ditutup otomatis dalam satu menit.'
    }
    const opens =
      values.status === 'SCHEDULED' &&
      !isOffline.value &&
      item.packageId !== null &&
      now >= startsAt - item.policy.autoOpenLeadMinutes * MINUTE_MS &&
      now < endsAt
    return opens
      ? 'Status otomatis aktif: kegiatan akan dibuka otomatis dalam satu menit.'
      : null
  })

  const onSubmit = handleSubmit(async (form) => {
    const item = activity()
    if (item === null) return
    saveError.value = null
    try {
      await examActivityApi.updateStatus(item.id, form.status)
    } catch (err: unknown) {
      saveError.value = readServiceError(err, 'Status kegiatan gagal disimpan.')
      return
    }
    toast.success('Status kegiatan disimpan.')
    onSaved()
  })

  return {
    isSubmitting,
    saveError,
    isOffline,
    needsPackage,
    sharesWithoutPackage,
    stopsRunning,
    opensBefore,
    opensAfter,
    autoWarning,
    onSubmit,
  }
}
