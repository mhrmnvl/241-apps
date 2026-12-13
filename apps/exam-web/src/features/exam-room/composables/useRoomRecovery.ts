import { computed, ref } from 'vue'
import type { RecoveryAction, RoomMonitorParticipant } from '../types'

const MAX_TOTAL_EXTRA_MINUTES = 180
const MS_PER_MINUTE = 60_000

export function useRoomRecovery() {
  const recoveryTarget = ref<RoomMonitorParticipant | null>(null)
  const recoveryAction = ref<RecoveryAction>('reopen')

  function openRecovery(row: RoomMonitorParticipant, action: RecoveryAction) {
    recoveryTarget.value = row
    recoveryAction.value = action
  }

  const recoveryMaxExtendMinutes = computed(() => {
    const session = recoveryTarget.value?.session
    if (session == null) return null
    const windowMinutes = Math.floor(
      (Date.parse(session.scheduleEndsAt) - Date.parse(session.deadline)) /
        MS_PER_MINUTE,
    )
    return Math.max(
      0,
      Math.min(windowMinutes, MAX_TOTAL_EXTRA_MINUTES - session.extraMinutes),
    )
  })

  const recoveryWindowOpen = computed(() => {
    const session = recoveryTarget.value?.session
    if (session == null) return true
    const windowEnd = Math.max(
      Date.parse(session.scheduleEndsAt),
      Date.parse(session.deadline) + session.extraMinutes * MS_PER_MINUTE,
    )
    return Date.now() <= windowEnd
  })

  return {
    recoveryTarget,
    recoveryAction,
    openRecovery,
    recoveryMaxExtendMinutes,
    recoveryWindowOpen,
  }
}
