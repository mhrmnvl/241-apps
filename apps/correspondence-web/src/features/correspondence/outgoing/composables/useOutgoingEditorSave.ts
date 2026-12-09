import type { ComputedRef, Ref } from 'vue'
import type { Router } from 'vue-router'
import { toast } from 'vue-sonner'
import { extractCorrespondenceError } from '@/shared/api/errorMessage'
import {
  buildCreateOutgoingPayload,
  buildUpdateOutgoingPayload,
  validateEditorForm,
} from '../schemas/outgoingEditorPayload'
import type {
  CreateOutgoingLetterPayload,
  OutgoingEditorForm,
  OutgoingLetter,
  OutgoingLetterMode,
  UpdateOutgoingLetterPayload,
} from '../types'

export interface OutgoingEditorSaveDeps {
  router: Router
  form: OutgoingEditorForm
  formError: Ref<string | null>
  letterId: ComputedRef<string | undefined>
  isNewMode: ComputedRef<boolean>
  isCategoryLocked: ComputedRef<boolean>
  canSignDigital: ComputedRef<boolean>
  letter: Ref<OutgoingLetter | undefined>
  createLetter: (
    payload: CreateOutgoingLetterPayload,
  ) => Promise<OutgoingLetter>
  updateLetter: (input: {
    id: string
    payload: UpdateOutgoingLetterPayload
  }) => Promise<OutgoingLetter>
  issueLetter: (id: string) => Promise<OutgoingLetter>
  duplicateLetter: (id: string) => Promise<OutgoingLetter>
}

export function createOutgoingEditorSave(deps: OutgoingEditorSaveDeps) {
  async function handleSave(issueAfterSave: boolean): Promise<void> {
    deps.formError.value = null
    const validated = validateEditorForm(deps.form, issueAfterSave)
    if (!validated.ok) {
      deps.formError.value = validated.error
      return
    }
    const resolvedMode: OutgoingLetterMode =
      !deps.isNewMode.value &&
      deps.letter.value?.status === 'RESERVED' &&
      deps.form.mode === 'COMPOSED'
        ? 'COMPOSED'
        : deps.form.mode

    try {
      if (deps.isNewMode.value) {
        const created = await deps.createLetter(
          buildCreateOutgoingPayload(
            deps.form,
            validated.decree,
            deps.canSignDigital.value,
            issueAfterSave,
          ),
        )
        toast.success(
          issueAfterSave
            ? `Surat diterbitkan (${created.letterNumber}).`
            : 'Draf surat keluar berhasil disimpan.',
        )
        await deps.router.push(`/outgoing/${created.id}`)
        return
      }
      if (!deps.letterId.value) return
      await deps.updateLetter({
        id: deps.letterId.value,
        payload: buildUpdateOutgoingPayload(
          deps.form,
          validated.decree,
          deps.canSignDigital.value,
          deps.isCategoryLocked.value,
          resolvedMode,
        ),
      })
      if (issueAfterSave) {
        const issued = await deps.issueLetter(deps.letterId.value)
        toast.success(`Surat berhasil diterbitkan (${issued.letterNumber}).`)
        return
      }
      toast.success('Perubahan surat keluar berhasil disimpan.')
    } catch (error: unknown) {
      deps.formError.value = extractCorrespondenceError(
        error,
        'Gagal menyimpan surat keluar.',
      )
    }
  }

  async function handleDuplicate(): Promise<void> {
    if (!deps.letterId.value) return
    try {
      const duplicated = await deps.duplicateLetter(deps.letterId.value)
      toast.success('Surat diduplikasi menjadi draf baru.')
      await deps.router.push(`/outgoing/${duplicated.id}`)
    } catch (error: unknown) {
      toast.error(
        extractCorrespondenceError(error, 'Gagal menduplikasi surat keluar.'),
      )
    }
  }

  return { handleSave, handleDuplicate }
}
