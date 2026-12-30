import type { PrayerCalendar } from '../utils/prayerCalendar'
import { portalClient, unwrap } from './clients'

export const prayerCalendarApi = {
  get: (): Promise<PrayerCalendar> =>
    unwrap(portalClient.GET('/portal/public/prayer-calendar')),
}
