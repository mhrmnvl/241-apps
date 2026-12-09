import { toast } from 'vue-sonner'
import { PAGINATION } from '../constants/pagination'

export function warnIfTruncated(total: number, shown: number): void {
  if (total <= shown) return
  const message = `Daftar terlalu panjang: hanya ${PAGINATION.REFERENCE_LIMIT} baris pertama yang dimuat.`
  toast.warning(message, { id: message })
}
