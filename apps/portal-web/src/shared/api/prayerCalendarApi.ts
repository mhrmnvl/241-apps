import type { PrayerCalendar, PrayerMonth } from '../utils/prayerCalendar'
import { portalClient, unwrap } from './clients'

export const prayerCalendarApi = {
  get: (): Promise<PrayerCalendar> =>
    unwrap(portalClient.GET('/portal/public/prayer-calendar')),
  getMonth: (period: string): Promise<PrayerMonth> => {
    const [year = 0, month = 0] = period.split('-').map(Number)
    return unwrap(
      portalClient.GET('/portal/public/prayer-calendar/{year}/{month}', {
        params: { path: { year, month } },
      }),
    )
  },
}
