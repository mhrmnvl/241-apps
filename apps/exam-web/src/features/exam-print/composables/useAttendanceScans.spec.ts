// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { effectScope, ref } from 'vue'
import type { AttendanceFile } from '../attendanceFileTypes'
import { scanItems } from '../components/attendanceScanCells'
import { attendanceFileService } from '../services/attendanceFileService'
import { useAttendanceScans } from './useAttendanceScans'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (code: string) => code === 'exam-events.manage',
  }),
}))
vi.mock('../services/attendanceFileService', () => ({
  attendanceFileService: {
    listAttendanceFiles: vi.fn(),
    downloadAttendanceFile: vi.fn(),
  },
}))

const file = (over: Partial<AttendanceFile>): AttendanceFile => ({
  id: 'f1',
  kind: 'STUDENT',
  day: '2026-11-18',
  roomId: 'r1',
  slotId: 's1',
  originalName: 'a.pdf',
  sizeBytes: 10,
  uploadedAt: '2026-11-18T00:00:00.000Z',
  uploadedById: 'u1',
  ...over,
})

const list = vi.mocked(attendanceFileService.listAttendanceFiles)

describe('useAttendanceScans', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('finds the scan of one room at one time and of one staff day', async () => {
    const room = file({})
    const staff = file({ id: 'f2', kind: 'STAFF', roomId: null, slotId: null })
    list.mockResolvedValue({ success: true, data: [room, staff] })
    const scans = effectScope().run(() =>
      useAttendanceScans('STUDENT', ref('e1')),
    )!
    await flushPromises()

    expect(list).toHaveBeenCalledWith('e1', { kind: 'STUDENT' })
    const day = '2026-11-18'
    expect(scans.scanOf({ day, roomId: 'r1', slotId: 's1' })?.id).toBe('f1')
    expect(scans.scanOf({ day, roomId: 'r1', slotId: 's2' })).toBeUndefined()
    expect(scans.scanOf({ day })?.id).toBe('f2')
    expect(scans.scanOf({ day: '2026-11-19' })).toBeUndefined()
  })

  it('forgets the scans of the event before', async () => {
    list.mockResolvedValueOnce({ success: true, data: [file({})] })
    list.mockResolvedValueOnce({ success: true, data: [] })
    const eventId = ref<string | null>('e1')
    const scans = effectScope().run(() =>
      useAttendanceScans('STUDENT', eventId),
    )!
    await flushPromises()
    scans.startUpload({ key: 'k', label: 'Ruang 1', day: '2026-11-18' })
    expect(scans.uploadOpen.value).toBe(true)

    eventId.value = 'e2'
    await flushPromises()

    expect(scans.uploadOpen.value).toBe(false)
    expect(
      scans.scanOf({ day: '2026-11-18', roomId: 'r1', slotId: 's1' }),
    ).toBeUndefined()
  })
})

describe('scanItems', () => {
  const labels = (scan: AttendanceFile | undefined, onUpload?: () => void) =>
    scanItems({}, { scanOf: () => scan, onDownload: vi.fn(), onUpload }).map(
      (item) => item.label,
    )

  it('offers upload to a manager and download to everyone once it is there', () => {
    expect(labels(undefined, vi.fn())).toEqual(['Unggah hasil pindai'])
    expect(labels(file({}), vi.fn())).toEqual([
      'Ganti hasil pindai',
      'Unduh hasil pindai',
    ])
    expect(labels(undefined)).toEqual([])
    expect(labels(file({}))).toEqual(['Unduh hasil pindai'])
  })
})
