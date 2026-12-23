import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { ServiceRequestError } from '@/shared/api/clients'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import type { RdmAccountFormValues } from '../schemas/rdmAccountSchema'
import type { RdmAccountResponseDto, RdmPushResponseDto } from '../types'

export function useRdmPush(
  teachingAssignmentId: () => string,
  isOpen: () => boolean,
) {
  const queryClient = useQueryClient()
  const account = ref<RdmAccountResponseDto | null>(null)
  const result = ref<RdmPushResponseDto | null>(null)
  const resendMessage = ref('')
  const error = ref('')

  const accountQuery = useQuery({
    queryKey: rdmKeys.account(),
    queryFn: () => rdmApi.getAccount(),
    enabled: computed(() => isOpen()),
    staleTime: 0,
  })

  watch(
    () => isOpen(),
    (open) => {
      if (!open) return
      result.value = null
      resendMessage.value = ''
      error.value = ''
      account.value = null
      void accountQuery.refetch()
    },
  )

  watch(
    () => accountQuery.data.value,
    (data) => {
      if (isOpen() && data) account.value = data
    },
    { immediate: true },
  )

  watch(
    () => accountQuery.error.value,
    (err) => {
      if (isOpen() && err) {
        error.value = readServiceError(err, 'Gagal memuat akun RDM.')
      }
    },
  )

  const saveAccountMutation = useMutation({
    mutationFn: (values: RdmAccountFormValues) =>
      rdmApi.saveAccount({
        username: values.username.trim(),
        password: values.password,
      }),
    onSuccess: (updated) => {
      account.value = updated
      queryClient.setQueryData(rdmKeys.account(), updated)
      error.value = ''
    },
    onError: (err) => {
      error.value = readServiceError(err, 'Gagal menyimpan akun RDM.')
    },
  })

  const pushMutation = useMutation({
    mutationFn: (confirmResend: boolean) =>
      rdmApi.push(teachingAssignmentId(), confirmResend),
    onSuccess: (res) => {
      result.value = res
      error.value = ''
      resendMessage.value = ''
    },
    onError: (err) => {
      const message = readServiceError(err, 'Gagal mengirim nilai ke RDM.')
      const isAlreadySent =
        err instanceof ServiceRequestError && err.code === 'RDM_ALREADY_SENT'
      if (isAlreadySent) resendMessage.value = message
      else error.value = message
    },
  })

  const needsAccount = computed(
    () => account.value !== null && !account.value.verifiedAt,
  )
  const busy = computed(
    () => saveAccountMutation.isPending.value || pushMutation.isPending.value,
  )

  return {
    account,
    result,
    resendMessage,
    error,
    needsAccount,
    busy,
    saveAccount: async (values: RdmAccountFormValues) => {
      error.value = ''
      try {
        await saveAccountMutation.mutateAsync(values)
      } catch {
        return
      }
    },
    push: async (confirmResend: boolean) => {
      error.value = ''
      resendMessage.value = ''
      try {
        await pushMutation.mutateAsync(confirmResend)
      } catch {
        return
      }
    },
  }
}
