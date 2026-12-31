export const queryKeys = {
  prayerCalendar: (day: string) => ['portal', 'prayer-calendar', day] as const,
  prayerMonth: (month: string) => ['portal', 'prayer-month', month] as const,
  homepage: ['portal', 'homepage'] as const,
  publicNavigation: ['portal', 'public-navigation'] as const,
}
