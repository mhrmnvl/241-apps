import type { components } from '@mts241alikhlash/presence-api'

export type DailyPresenceItem =
  components['schemas']['DailyPresenceListItemDto']
export type DailyPresence = components['schemas']['DailyPresenceDto']
export type DailyPresenceDetail =
  components['schemas']['DailyPresenceDetailDto']
export type PresenceCorrection = components['schemas']['PresenceCorrectionDto']
export type PresenceDayStatus = components['schemas']['PresenceDayStatus']
export type MyDailyPresence = components['schemas']['MyDailyPresenceDto']
export type PresenceRecap = components['schemas']['PresenceRecapDto']
export type PresenceRecapRow = components['schemas']['PresenceRecapRowDto']
export type PresenceRecapExportRow =
  components['schemas']['PresenceRecapExportRowDto']
export type CreateDailyPresenceInput =
  components['schemas']['CreateDailyPresenceInput']
export type UpdateDailyPresenceInput =
  components['schemas']['UpdateDailyPresenceInput']
