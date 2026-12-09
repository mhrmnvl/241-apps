import { toast } from 'vue-sonner'
import { getIndonesianErrorMessage } from './error-handler'
import { notifyIfOutage } from './notify-outage'

export function notifyError(err: unknown, fallback: string): void {
  if (notifyIfOutage(err)) return

  const message = getIndonesianErrorMessage(err, fallback)
  toast.error(message, { id: message })
}
