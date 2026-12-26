import { API_BASE_URL } from '@mts241alikhlash/web-shared/utils/auth-session'
import type { UpcomingAgenda } from '../types'

interface AgendaEnvelope {
  data?: UpcomingAgenda[]
}

export const agendaService = {
  upcoming: async (limit = 3): Promise<UpcomingAgenda[] | null> => {
    try {
      const response = await globalThis.fetch(
        `${API_BASE_URL}/portal/public/agenda?scope=upcoming&limit=${limit}`,
      )
      if (!response.ok) return null
      const payload = (await response.json()) as AgendaEnvelope
      return Array.isArray(payload.data) ? payload.data : []
    } catch {
      return null
    }
  },
}
