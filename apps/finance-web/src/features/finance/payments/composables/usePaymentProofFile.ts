import { ref } from 'vue'
import { validateProofFileSelection } from '../../shared/schemas/proofSchema'

export function usePaymentProofFile() {
  const proofFile = ref<File | null>(null)
  const proofError = ref<string | null>(null)

  function handleProofChange(event: Event) {
    const input = event.target as HTMLInputElement
    const selected = input.files?.[0]
    input.value = ''
    if (!selected) return
    const validationError = validateProofFileSelection(selected)
    if (validationError) {
      proofError.value = validationError
      proofFile.value = null
      return
    }
    proofError.value = null
    proofFile.value = selected
  }

  function clearProof() {
    proofFile.value = null
    proofError.value = null
  }

  return {
    proofFile,
    proofError,
    handleProofChange,
    clearProof,
  }
}
