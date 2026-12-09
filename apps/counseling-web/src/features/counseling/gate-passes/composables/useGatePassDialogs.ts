import { ref } from 'vue'
import { extractCounselingError } from '@/shared/format'
import type {
  CreateGatePassInput,
  GatePass,
  UpdateGatePassInput,
} from '../types'

interface GatePassDialogMutations {
  create: (payload: CreateGatePassInput) => Promise<GatePass>
  update: (payload: {
    id: string
    data: UpdateGatePassInput
  }) => Promise<GatePass>
}

export function useGatePassDialogs(mutations: GatePassDialogMutations) {
  const formOpen = ref(false)
  const returnOpen = ref(false)
  const slipOpen = ref(false)
  const cancelOpen = ref(false)
  const editing = ref<GatePass | null>(null)
  const returningPass = ref<GatePass | null>(null)
  const slipPass = ref<GatePass | null>(null)
  const cancellingPass = ref<GatePass | null>(null)
  const formError = ref<string | null>(null)
  const returnError = ref<string | null>(null)

  function openCreate() {
    editing.value = null
    formError.value = null
    formOpen.value = true
  }

  function openEdit(row: GatePass) {
    editing.value = row
    formError.value = null
    formOpen.value = true
  }

  function openReturn(row: GatePass) {
    returningPass.value = row
    returnError.value = null
    returnOpen.value = true
  }

  function openSlip(row: GatePass) {
    slipPass.value = row
    slipOpen.value = true
  }

  function openCancel(row: GatePass) {
    cancellingPass.value = row
    cancelOpen.value = true
  }

  async function handleCreate(payload: CreateGatePassInput) {
    formError.value = null
    try {
      await mutations.create(payload)
      formOpen.value = false
    } catch (err: unknown) {
      formError.value = extractCounselingError(
        err,
        'Gagal mencatat izin keluar-masuk.',
      )
    }
  }

  async function handleUpdate(payload: {
    id: string
    data: UpdateGatePassInput
  }) {
    formError.value = null
    try {
      await mutations.update(payload)
      formOpen.value = false
    } catch (err: unknown) {
      formError.value = extractCounselingError(
        err,
        'Gagal memperbarui catatan izin.',
      )
    }
  }

  async function handleMarkReturned(payload: {
    id: string
    data: UpdateGatePassInput
  }) {
    returnError.value = null
    try {
      await mutations.update(payload)
      returnOpen.value = false
    } catch (err: unknown) {
      returnError.value = extractCounselingError(
        err,
        'Gagal menandai santri kembali.',
      )
    }
  }

  async function handleConfirmCancel() {
    if (!cancellingPass.value) return
    try {
      await mutations.update({
        id: cancellingPass.value.id,
        data: { status: 'CANCELLED' },
      })
      cancelOpen.value = false
    } catch {
      return
    }
  }

  return {
    formOpen,
    returnOpen,
    slipOpen,
    cancelOpen,
    editing,
    returningPass,
    slipPass,
    cancellingPass,
    formError,
    returnError,
    openCreate,
    openEdit,
    openReturn,
    openSlip,
    openCancel,
    handleCreate,
    handleUpdate,
    handleMarkReturned,
    handleConfirmCancel,
  }
}
