import { toast } from 'vue-sonner'
import { formatNumber } from './format'

export function warnIfTruncated(total: number, shown: number): void {
  if (total <= shown) return
  const message = `Daftar terlalu panjang: hanya ${formatNumber(shown)} baris pertama yang dimuat.`
  toast.warning(message, { id: message })
}
