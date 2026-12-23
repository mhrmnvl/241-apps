import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { toTimeInput } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { timeSlotApi } from '../api/timeSlotApi'
import {
  addMinutes,
  durationBetween,
  shiftEndWithStart,
} from '../domain/time-of-day'
import type { TimeSlot, TimeSlotType } from '../types'

const FIRST_START_TIME = '07:00'

export interface EditableTimeSlotRow {
  id: string | null
  name: string
  startTime: string
  endTime: string
  order: number
  typeId: string
  saving: boolean
  original: string
}

function snapshot(row: EditableTimeSlotRow): string {
  return JSON.stringify({
    name: row.name,
    startTime: row.startTime,
    endTime: row.endTime,
    order: row.order,
    typeId: row.typeId,
  })
}

function toRow(timeSlot: TimeSlot): EditableTimeSlotRow {
  const row: EditableTimeSlotRow = {
    id: timeSlot.id,
    name: timeSlot.name,
    startTime: toTimeInput(timeSlot.startTime),
    endTime: toTimeInput(timeSlot.endTime),
    order: timeSlot.order,
    typeId: timeSlot.type.id || timeSlot.typeId,
    saving: false,
    original: '',
  }
  row.original = snapshot(row)
  return row
}

function validate(row: EditableTimeSlotRow): string | null {
  if (!row.name.trim()) return 'Nama jam wajib diisi.'
  if (!row.startTime) return 'Waktu mulai wajib diisi.'
  if (!row.endTime) return 'Waktu selesai wajib diisi.'
  if (!row.typeId) return 'Tipe jam wajib dipilih.'
  if (row.order < 1) return 'Urutan minimal 1.'
  return null
}

function buildPayload(row: EditableTimeSlotRow) {
  return {
    name: row.name.trim(),
    startTime: row.startTime,
    endTime: row.endTime,
    order: row.order,
    typeId: row.typeId,
  }
}

export function useTimeSlotManager() {
  const rows = ref<EditableTimeSlotRow[]>([])
  const types = ref<TimeSlotType[]>([])
  const loading = ref(false)

  function isDirty(row: EditableTimeSlotRow): boolean {
    return row.id === null || snapshot(row) !== row.original
  }

  async function load() {
    loading.value = true
    try {
      const [slots, typeList] = await Promise.all([
        timeSlotApi.list(),
        timeSlotApi.listTypes(),
      ])
      rows.value = [...slots].sort((a, b) => a.order - b.order).map(toRow)
      types.value = typeList
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal memuat data jam pelajaran.'),
      )
    } finally {
      loading.value = false
    }
  }

  function addRow() {
    const maxOrder = rows.value.reduce(
      (max, row) => Math.max(max, row.order),
      0,
    )
    const last = rows.value[rows.value.length - 1]
    rows.value.push({
      id: null,
      name: '',
      startTime: last?.endTime || FIRST_START_TIME,
      endTime: '',
      order: maxOrder + 1,
      typeId: '',
      saving: false,
      original: '',
    })
  }

  function applyType(row: EditableTimeSlotRow, typeId: string) {
    row.typeId = typeId
    const minutes = types.value.find(
      (t) => t.id === typeId,
    )?.defaultDurationMinutes
    if (minutes && row.startTime)
      row.endTime = addMinutes(row.startTime, minutes)
  }

  function applyStart(row: EditableTimeSlotRow, startTime: string) {
    row.endTime = shiftEndWithStart(row.startTime, startTime, row.endTime)
    row.startTime = startTime
  }

  function gapBefore(index: number): number | null {
    const previous = rows.value[index - 1]
    const row = rows.value[index]
    if (!previous?.endTime || !row?.startTime) return null
    const gap = durationBetween(previous.endTime, row.startTime)
    return gap === null || gap === 0 ? null : gap
  }

  async function persistRow(row: EditableTimeSlotRow) {
    row.saving = true
    try {
      const payload = buildPayload(row)
      if (row.id) {
        await timeSlotApi.update(row.id, payload)
      } else {
        const created = await timeSlotApi.create(payload)
        row.id = created.id
      }
      row.original = snapshot(row)
    } finally {
      row.saving = false
    }
  }

  async function deleteRow(row: EditableTimeSlotRow, index: number) {
    if (row.id === null) {
      rows.value.splice(index, 1)
      return { success: true }
    }
    try {
      await timeSlotApi.remove(row.id)
      rows.value.splice(index, 1)
      toast.success('Jam pelajaran dihapus.')
      return { success: true }
    } catch (error: unknown) {
      toast.error(readServiceError(error, 'Gagal menghapus jam pelajaran.'))
      return { success: false }
    }
  }

  async function saveAll() {
    const dirtyRows = rows.value.filter(isDirty)
    if (dirtyRows.length === 0) {
      toast.info('Tidak ada perubahan untuk disimpan.')
      return { success: true }
    }
    for (const row of dirtyRows) {
      const error = validate(row)
      if (error) {
        toast.error(`Baris urutan ke-${row.order}: ${error}`)
        return { success: false }
      }
    }
    loading.value = true
    try {
      await Promise.all(dirtyRows.map(persistRow))
      toast.success('Semua perubahan jam pelajaran berhasil disimpan.')
      return { success: true }
    } catch (error: unknown) {
      toast.error(
        readServiceError(error, 'Gagal menyimpan beberapa jam pelajaran.'),
      )
      await load()
      return { success: false }
    } finally {
      loading.value = false
    }
  }

  return {
    rows,
    types,
    loading,
    hasChanges: computed(() => rows.value.some(isDirty)),
    load,
    addRow,
    applyType,
    applyStart,
    gapBefore,
    saveAll,
    deleteRow,
    isDirty,
  }
}
