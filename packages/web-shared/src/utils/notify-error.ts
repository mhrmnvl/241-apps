import { toast } from 'vue-sonner'
import { readServiceError } from './error-reader'
import { notifyIfOutage } from './notify-outage'

export function notifyError(err: unknown, fallback: string): void {
  if (notifyIfOutage(err)) return

  const message = readServiceError(err, fallback)
  toast.error(message, { id: message })
}
