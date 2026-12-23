import { accountApi } from '../api/accountApi'
import type { ChangePasswordPayload } from '../types'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'

export const accountService = {
  changePassword: async (userId: string, payload: ChangePasswordPayload) => {
    try {
      await accountApi.changePassword(userId, payload)
      toast.success('Password berhasil diganti')
      return { success: true }
    } catch (error) {
      toast.error('Gagal mengganti password', {
        description: readServiceError(
          error,
          'Terjadi kesalahan saat mengganti password.',
        ),
      })
      return { success: false }
    }
  },
}
