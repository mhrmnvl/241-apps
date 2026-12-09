import { ref } from 'vue'
import type { Router } from 'vue-router'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import type {
  CreateExternalResult,
  CreateOutgoingLetterPayload,
  OutgoingLetter,
  ReserveOutgoingLetterPayload,
  VoidOutgoingLetterPayload,
} from '../types'

export interface OutgoingListDialogDeps {
  router: Router
  reserve: (payload: ReserveOutgoingLetterPayload) => Promise<OutgoingLetter>
  createExternal: (input: {
    payload: CreateOutgoingLetterPayload
    archiveFile: File | null
  }) => Promise<CreateExternalResult>
  uploadArchive: (input: { id: string; file: File }) => Promise<OutgoingLetter>
  voidLetter: (input: {
    id: string
    payload: VoidOutgoingLetterPayload
  }) => Promise<OutgoingLetter>
  duplicate: (id: string) => Promise<OutgoingLetter>
}

export function useOutgoingListDialogs(deps: OutgoingListDialogDeps) {
  const filterOpen = ref(false)

  const reserveDialogOpen = ref(false)
  const reserveError = ref<string | null>(null)
  const reservedLetter = ref<OutgoingLetter | null>(null)

  const externalDialogOpen = ref(false)
  const externalError = ref<string | null>(null)

  const uploadScanOpen = ref(false)
  const uploadScanLetter = ref<OutgoingLetter | null>(null)
  const uploadScanError = ref<string | null>(null)

  const voidDialogOpen = ref(false)
  const voidTargetLetter = ref<OutgoingLetter | null>(null)
  const voidError = ref<string | null>(null)

  function openReserveDialog(): void {
    reserveError.value = null
    reservedLetter.value = null
    reserveDialogOpen.value = true
  }

  function openExternalDialog(): void {
    externalError.value = null
    externalDialogOpen.value = true
  }

  function openUploadScanDialog(letter: OutgoingLetter): void {
    uploadScanLetter.value = letter
    uploadScanError.value = null
    uploadScanOpen.value = true
  }

  function openVoidDialog(letter: OutgoingLetter): void {
    voidTargetLetter.value = letter
    voidError.value = null
    voidDialogOpen.value = true
  }

  async function handleReserveSubmit(
    payload: ReserveOutgoingLetterPayload,
  ): Promise<void> {
    reserveError.value = null
    try {
      reservedLetter.value = await deps.reserve(payload)
    } catch (error: unknown) {
      reserveError.value = extractCorrespondenceError(
        error,
        'Gagal memesan nomor surat.',
      )
    }
  }

  function handleOpenReservedEditor(id: string): void {
    reserveDialogOpen.value = false
    void deps.router.push(`/outgoing/${id}`)
  }

  async function handleExternalSubmit(payload: {
    data: CreateOutgoingLetterPayload
    archiveFile: File | null
  }): Promise<void> {
    externalError.value = null
    try {
      await deps.createExternal({
        payload: payload.data,
        archiveFile: payload.archiveFile,
      })
      externalDialogOpen.value = false
    } catch (error: unknown) {
      externalError.value = extractCorrespondenceError(
        error,
        'Gagal menyimpan arsip surat eksternal.',
      )
    }
  }

  async function handleUploadScanSubmit(payload: {
    id: string
    file: File
  }): Promise<void> {
    uploadScanError.value = null
    try {
      await deps.uploadArchive(payload)
      uploadScanOpen.value = false
    } catch (error: unknown) {
      uploadScanError.value = extractCorrespondenceError(
        error,
        'Gagal mengunggah berkas scan arsip.',
      )
    }
  }

  async function handleVoidSubmit(payload: {
    id: string
    voidReason: string
  }): Promise<void> {
    voidError.value = null
    try {
      await deps.voidLetter({
        id: payload.id,
        payload: { voidReason: payload.voidReason },
      })
      voidDialogOpen.value = false
    } catch (error: unknown) {
      voidError.value = extractCorrespondenceError(
        error,
        'Gagal membatalkan surat keluar.',
      )
    }
  }

  async function handleDuplicate(letter: OutgoingLetter): Promise<void> {
    try {
      const duplicated = await deps.duplicate(letter.id)
      void deps.router.push(`/outgoing/${duplicated.id}`)
    } catch {
      return
    }
  }

  return {
    filterOpen,
    reserveDialogOpen,
    reserveError,
    reservedLetter,
    externalDialogOpen,
    externalError,
    uploadScanOpen,
    uploadScanLetter,
    uploadScanError,
    voidDialogOpen,
    voidTargetLetter,
    voidError,
    setFilterOpen: (val: boolean) => {
      filterOpen.value = val
    },
    setReserveDialogOpen: (val: boolean) => {
      reserveDialogOpen.value = val
    },
    setExternalDialogOpen: (val: boolean) => {
      externalDialogOpen.value = val
    },
    setUploadScanOpen: (val: boolean) => {
      uploadScanOpen.value = val
    },
    setVoidDialogOpen: (val: boolean) => {
      voidDialogOpen.value = val
    },
    openReserveDialog,
    openExternalDialog,
    openUploadScanDialog,
    openVoidDialog,
    handleReserveSubmit,
    handleOpenReservedEditor,
    handleExternalSubmit,
    handleUploadScanSubmit,
    handleVoidSubmit,
    handleDuplicate,
  }
}
