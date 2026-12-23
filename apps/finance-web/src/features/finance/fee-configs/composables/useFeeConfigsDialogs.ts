import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref } from 'vue'
import type {
  CreateConcessionPayload,
  CreateFeePackagePayload,
  CreateFeeTypePayload,
  FeePackageItem,
  FeeTypeItem,
  StudentFeeConcessionItem,
  UpdateConcessionPayload,
  UpdateFeePackagePayload,
  UpdateFeeTypePayload,
} from '../../shared/types'

interface FeeConfigDialogActions {
  createFeeType: (payload: CreateFeeTypePayload) => Promise<FeeTypeItem>
  updateFeeType: (args: {
    id: string
    payload: UpdateFeeTypePayload
  }) => Promise<FeeTypeItem>
  toggleFeeType: (args: { id: string; payload: UpdateFeeTypePayload }) => void
  createFeePackage: (
    payload: CreateFeePackagePayload,
  ) => Promise<FeePackageItem>
  updateFeePackage: (args: {
    id: string
    payload: UpdateFeePackagePayload
  }) => Promise<FeePackageItem>
  toggleFeePackage: (args: {
    id: string
    payload: UpdateFeePackagePayload
  }) => void
  createConcession: (
    payload: CreateConcessionPayload,
  ) => Promise<StudentFeeConcessionItem>
  updateConcession: (args: {
    id: string
    payload: UpdateConcessionPayload
  }) => Promise<StudentFeeConcessionItem>
  toggleConcession: (args: {
    id: string
    payload: UpdateConcessionPayload
  }) => void
}

export function useFeeConfigsDialogs(actions: FeeConfigDialogActions) {
  const feeTypeDialogOpen = ref(false)
  const editingFeeType = ref<FeeTypeItem | null>(null)
  const feeTypeFormError = ref<string | null>(null)

  const feePackageDialogOpen = ref(false)
  const editingFeePackage = ref<FeePackageItem | null>(null)
  const feePackageFormError = ref<string | null>(null)

  const concessionDialogOpen = ref(false)
  const editingConcession = ref<StudentFeeConcessionItem | null>(null)
  const concessionFormError = ref<string | null>(null)

  function openCreateFeeType() {
    editingFeeType.value = null
    feeTypeFormError.value = null
    feeTypeDialogOpen.value = true
  }

  function openEditFeeType(row: FeeTypeItem) {
    editingFeeType.value = row
    feeTypeFormError.value = null
    feeTypeDialogOpen.value = true
  }

  async function handleCreateFeeType(payload: CreateFeeTypePayload) {
    feeTypeFormError.value = null
    try {
      await actions.createFeeType(payload)
      feeTypeDialogOpen.value = false
    } catch (error: unknown) {
      feeTypeFormError.value = readServiceError(
        error,
        'Gagal menyimpan jenis biaya.',
      )
    }
  }

  async function handleUpdateFeeType(payload: {
    id: string
    data: UpdateFeeTypePayload
  }) {
    feeTypeFormError.value = null
    try {
      await actions.updateFeeType({ id: payload.id, payload: payload.data })
      feeTypeDialogOpen.value = false
    } catch (error: unknown) {
      feeTypeFormError.value = readServiceError(
        error,
        'Gagal memperbarui jenis biaya.',
      )
    }
  }

  function toggleFeeTypeStatus(row: FeeTypeItem) {
    actions.toggleFeeType({ id: row.id, payload: { isActive: !row.isActive } })
  }

  function openCreateFeePackage() {
    editingFeePackage.value = null
    feePackageFormError.value = null
    feePackageDialogOpen.value = true
  }

  function openEditFeePackage(row: FeePackageItem) {
    editingFeePackage.value = row
    feePackageFormError.value = null
    feePackageDialogOpen.value = true
  }

  async function handleCreateFeePackage(payload: CreateFeePackagePayload) {
    feePackageFormError.value = null
    try {
      await actions.createFeePackage(payload)
      feePackageDialogOpen.value = false
    } catch (error: unknown) {
      feePackageFormError.value = readServiceError(
        error,
        'Gagal menyimpan paket biaya.',
      )
    }
  }

  async function handleUpdateFeePackage(payload: {
    id: string
    data: UpdateFeePackagePayload
  }) {
    feePackageFormError.value = null
    try {
      await actions.updateFeePackage({ id: payload.id, payload: payload.data })
      feePackageDialogOpen.value = false
    } catch (error: unknown) {
      feePackageFormError.value = readServiceError(
        error,
        'Gagal memperbarui paket biaya.',
      )
    }
  }

  function toggleFeePackageStatus(row: FeePackageItem) {
    actions.toggleFeePackage({
      id: row.id,
      payload: { isActive: !row.isActive },
    })
  }

  function openCreateConcession() {
    editingConcession.value = null
    concessionFormError.value = null
    concessionDialogOpen.value = true
  }

  function openEditConcession(row: StudentFeeConcessionItem) {
    editingConcession.value = row
    concessionFormError.value = null
    concessionDialogOpen.value = true
  }

  async function handleCreateConcession(payload: CreateConcessionPayload) {
    concessionFormError.value = null
    try {
      await actions.createConcession(payload)
      concessionDialogOpen.value = false
    } catch (error: unknown) {
      concessionFormError.value = readServiceError(
        error,
        'Gagal menyimpan keringanan santri.',
      )
    }
  }

  async function handleUpdateConcession(payload: {
    id: string
    data: UpdateConcessionPayload
  }) {
    concessionFormError.value = null
    try {
      await actions.updateConcession({ id: payload.id, payload: payload.data })
      concessionDialogOpen.value = false
    } catch (error: unknown) {
      concessionFormError.value = readServiceError(
        error,
        'Gagal memperbarui keringanan santri.',
      )
    }
  }

  function toggleConcessionStatus(row: StudentFeeConcessionItem) {
    actions.toggleConcession({
      id: row.id,
      payload: { isActive: !row.isActive },
    })
  }

  return {
    feeTypeDialogOpen,
    editingFeeType,
    feeTypeFormError,
    feePackageDialogOpen,
    editingFeePackage,
    feePackageFormError,
    concessionDialogOpen,
    editingConcession,
    concessionFormError,
    openCreateFeeType,
    openEditFeeType,
    handleCreateFeeType,
    handleUpdateFeeType,
    toggleFeeTypeStatus,
    openCreateFeePackage,
    openEditFeePackage,
    handleCreateFeePackage,
    handleUpdateFeePackage,
    toggleFeePackageStatus,
    openCreateConcession,
    openEditConcession,
    handleCreateConcession,
    handleUpdateConcession,
    toggleConcessionStatus,
  }
}
