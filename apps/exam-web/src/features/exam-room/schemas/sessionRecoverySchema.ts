import * as z from 'zod'
import { toTypedSchema } from '@mts241alikhlash/ui/form'
import { examRoomService } from '../services/examRoomService'
import type { RecoveryAction } from '../types'

export const RECOVERY_TITLES: Record<RecoveryAction, string> = {
  release: 'Lepas Perangkat',
  reopen: 'Buka Kembali Sesi',
  reset: 'Reset Ulang Sesi',
  'extend-time': 'Tambah Waktu Ujian',
  'allow-late': 'Izinkan Masuk Terlambat',
}

export const RECOVERY_DESCRIPTIONS: Record<RecoveryAction, string> = {
  release:
    'Perangkat siswa dilepas dan siswa masuk lagi dengan token; jawaban yang sudah tersimpan tetap ada dan sisa waktunya tidak berubah.',
  reopen:
    'Jawaban siswa tetap tersimpan dan sesi dilanjutkan dari waktu tersisa.',
  reset:
    'Semua jawaban siswa dihapus dan sesi dimulai dari awal. Tindakan ini permanen.',
  'extend-time': 'Tambahan waktu hanya berlaku untuk sesi siswa ini.',
  'allow-late':
    'Siswa boleh memulai ujian melewati batas toleransi keterlambatan.',
}

export function buildRecoverySchema(
  getContext: () => { action: RecoveryAction; extendLimit: number },
) {
  return toTypedSchema(
    z
      .object({
        reason: z
          .string()
          .trim()
          .min(5, 'Alasan minimal 5 karakter')
          .max(300, 'Alasan maksimal 300 karakter'),
        minutes: z.number().optional(),
      })
      .superRefine((value, ctx) => {
        const { action, extendLimit } = getContext()
        if (action !== 'extend-time') return
        if (value.minutes === undefined || Number.isNaN(value.minutes)) {
          ctx.addIssue({
            code: 'custom',
            path: ['minutes'],
            message: 'Tambahan menit wajib diisi',
          })
          return
        }
        if (!Number.isInteger(value.minutes)) {
          ctx.addIssue({
            code: 'custom',
            path: ['minutes'],
            message: 'Tambahan menit harus bilangan bulat',
          })
          return
        }
        if (value.minutes < 1) {
          ctx.addIssue({
            code: 'custom',
            path: ['minutes'],
            message: 'Tambahan menit minimal 1',
          })
          return
        }
        if (value.minutes > Math.max(extendLimit, 1)) {
          ctx.addIssue({
            code: 'custom',
            path: ['minutes'],
            message: `Tambahan menit maksimal ${extendLimit}`,
          })
        }
      }),
  )
}

export async function dispatchRecoveryAction(params: {
  action: RecoveryAction
  roomId: string
  sessionId: string
  studentId: string
  reason: string
  minutes: number
}): Promise<boolean> {
  if (params.action === 'release') {
    return examRoomService.releaseSession(params.sessionId, params.reason)
  }
  if (params.action === 'reopen') {
    return examRoomService.reopenSession(params.sessionId, params.reason)
  }
  if (params.action === 'reset') {
    return examRoomService.resetSession(params.sessionId, params.reason)
  }
  if (params.action === 'extend-time') {
    return examRoomService.extendTime(
      params.sessionId,
      params.minutes,
      params.reason,
    )
  }
  return examRoomService.allowLate(
    params.roomId,
    params.studentId,
    params.reason,
  )
}
