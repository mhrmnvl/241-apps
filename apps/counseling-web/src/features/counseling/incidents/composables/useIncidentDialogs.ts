import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import { incidentsService } from '../services/incidentsService'
import type {
  CreateIncidentInput,
  Incident,
  IncidentDetail,
  UpdateIncidentInput,
} from '../types'

interface IncidentDialogMutations {
  create: (payload: CreateIncidentInput) => Promise<IncidentDetail>
  update: (payload: {
    id: string
    data: UpdateIncidentInput
  }) => Promise<IncidentDetail>
}

export function useIncidentDialogs(mutations: IncidentDialogMutations) {
  const violationOpen = ref(false)
  const tardinessOpen = ref(false)
  const slipOpen = ref(false)
  const isViolationEdit = ref(false)
  const loadingEdit = ref(false)
  const editLoadError = ref<string | null>(null)
  const editingViolation = ref<IncidentDetail | null>(null)
  const editingTardiness = ref<Incident | null>(null)
  const slipIncident = ref<Incident | null>(null)
  const formError = ref<string | null>(null)
  let editSerial = 0

  function openCreateViolation() {
    editSerial += 1
    isViolationEdit.value = false
    loadingEdit.value = false
    editLoadError.value = null
    editingViolation.value = null
    formError.value = null
    violationOpen.value = true
  }

  function openCreateTardiness() {
    editingTardiness.value = null
    formError.value = null
    tardinessOpen.value = true
  }

  async function openEdit(row: Incident) {
    formError.value = null
    if (row.kind === 'TARDINESS') {
      editingTardiness.value = row
      tardinessOpen.value = true
      return
    }
    editSerial += 1
    const serial = editSerial
    isViolationEdit.value = true
    editingViolation.value = null
    editLoadError.value = null
    loadingEdit.value = true
    violationOpen.value = true
    try {
      const detail = await incidentsService.getById(row.id)
      if (!violationOpen.value || serial !== editSerial) return
      editingViolation.value = detail
    } catch (err: unknown) {
      if (!violationOpen.value || serial !== editSerial) return
      editLoadError.value = readServiceError(
        err,
        'Gagal memuat detail pelanggaran.',
      )
    } finally {
      if (serial === editSerial) {
        loadingEdit.value = false
      }
    }
  }

  function openSlip(row: Incident) {
    slipIncident.value = row
    slipOpen.value = true
  }

  async function handleCreate(payload: CreateIncidentInput) {
    formError.value = null
    try {
      await mutations.create(payload)
      violationOpen.value = false
      tardinessOpen.value = false
    } catch (err: unknown) {
      formError.value = readServiceError(
        err,
        'Gagal menyimpan catatan insiden.',
      )
    }
  }

  async function handleUpdate(payload: {
    id: string
    data: UpdateIncidentInput
  }) {
    formError.value = null
    try {
      await mutations.update(payload)
      violationOpen.value = false
      tardinessOpen.value = false
    } catch (err: unknown) {
      formError.value = readServiceError(
        err,
        'Gagal memperbarui catatan insiden.',
      )
    }
  }

  return {
    violationOpen,
    tardinessOpen,
    slipOpen,
    isViolationEdit,
    loadingEdit,
    editLoadError,
    editingViolation,
    editingTardiness,
    slipIncident,
    formError,
    openCreateViolation,
    openCreateTardiness,
    openEdit,
    openSlip,
    handleCreate,
    handleUpdate,
  }
}
