import { ref } from 'vue'
import { extractCounselingError } from '@/shared/format'
import { activitiesService } from '../services/activitiesService'
import type {
  Activity,
  ActivityDetail,
  CreateActivityInput,
  UpdateActivityInput,
} from '../types'

interface ActivityDialogMutations {
  create: (payload: CreateActivityInput) => Promise<ActivityDetail>
  update: (payload: {
    id: string
    data: UpdateActivityInput
  }) => Promise<ActivityDetail>
}

export function useActivityDialogs(mutations: ActivityDialogMutations) {
  const formOpen = ref(false)
  const isEditMode = ref(false)
  const loadingEdit = ref(false)
  const editLoadError = ref<string | null>(null)
  const editing = ref<ActivityDetail | null>(null)
  const formError = ref<string | null>(null)
  let editSerial = 0

  function openCreate() {
    editSerial += 1
    isEditMode.value = false
    loadingEdit.value = false
    editLoadError.value = null
    editing.value = null
    formError.value = null
    formOpen.value = true
  }

  async function openEdit(row: Activity) {
    editSerial += 1
    const serial = editSerial
    formError.value = null
    isEditMode.value = true
    editing.value = null
    editLoadError.value = null
    loadingEdit.value = true
    formOpen.value = true
    try {
      const detail = await activitiesService.getById(row.id)
      if (!formOpen.value || serial !== editSerial) return
      editing.value = detail
    } catch (err: unknown) {
      if (!formOpen.value || serial !== editSerial) return
      editLoadError.value = extractCounselingError(
        err,
        'Gagal memuat detail kegiatan.',
      )
    } finally {
      if (serial === editSerial) {
        loadingEdit.value = false
      }
    }
  }

  async function handleCreate(payload: CreateActivityInput) {
    formError.value = null
    try {
      await mutations.create(payload)
      formOpen.value = false
    } catch (err: unknown) {
      formError.value = extractCounselingError(
        err,
        'Gagal menyimpan kegiatan baru.',
      )
    }
  }

  async function handleUpdate(payload: {
    id: string
    data: UpdateActivityInput
  }) {
    formError.value = null
    try {
      await mutations.update(payload)
      formOpen.value = false
    } catch (err: unknown) {
      formError.value = extractCounselingError(
        err,
        'Gagal memperbarui data kegiatan.',
      )
    }
  }

  return {
    formOpen,
    isEditMode,
    loadingEdit,
    editLoadError,
    editing,
    formError,
    openCreate,
    openEdit,
    handleCreate,
    handleUpdate,
  }
}
