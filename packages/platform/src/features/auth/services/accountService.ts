import { accountApi } from '../api/accountApi'
import type { ChangePasswordPayload } from '../types'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'

export const accountService = {
  changePassword: async (userId: string, payload: ChangePasswordPayload) => {
    try {
      await accountApi.changePassword(userId, payload)
      toast.success('Kata sandi berhasil diganti')
      return { success: true }
    } catch (error) {
      toast.error('Gagal mengganti kata sandi', {
        description: readServiceError(
          error,
          'Terjadi kesalahan saat mengganti kata sandi.',
        ),
      })
      return { success: false }
    }
  },
}
