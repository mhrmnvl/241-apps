<script setup lang="ts">
import { computed } from 'vue'
import LetterheadKop from '@/features/exam-room/components/LetterheadKop.vue'
import { useCardHeader } from '@/features/exam-room/components/cardHeader'
import {
  compareGrade,
  gradeOfClassroom,
} from '@/features/exam-shared/classroomName'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import { formatPrintDate, formatPrintTime } from '../format'
import type { PrintPack, PrintSchedule } from '../types'

const header = useCardHeader()

const props = defineProps<{
  event: PrintPack['event']
  schedules: PrintSchedule[]
}>()

interface Entry {
  title: string
  classes: string[]
  whole: boolean
}

interface Slot {
  key: string
  number: number
  startsAt: string
  endsAt: string
  cells: Entry[][]
}

interface Day {
  key: string
  label: string
  slots: Slot[]
}

const dayKey = (iso: string): string =>
  new Intl.DateTimeFormat('en-CA', {
    timeZone: 'Asia/Jakarta',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).format(new Date(iso))

const { subjectOf: subjectOfPackage } = usePackageSubjects()

const subjectOf = (item: PrintSchedule): string =>
  subjectOfPackage(item.packageId ?? null, item.packageTitle ?? null)

const classLabel = (name: string | null | undefined): string =>
  (name ?? '-').replace(/^Kelas\s+/i, '')

const rows = computed(() =>
  props.schedules.filter((item) => item.status !== 'CANCELLED'),
)

const grades = computed(() =>
  [
    ...new Set(
      rows.value.map((item) => gradeOfClassroom(item.classroomName ?? null)),
    ),
  ]
    .filter((grade) => grade !== '-')
    .sort(compareGrade),
)

const classesOfGrade = computed(() => {
  const map = new Map<string, Set<string>>()
  for (const item of rows.value) {
    const grade = gradeOfClassroom(item.classroomName ?? null)
    map.set(
      grade,
      (map.get(grade) ?? new Set()).add(classLabel(item.classroomName)),
    )
  }
  return map
})

const days = computed<Day[]>(() => {
  const byDay = new Map<string, PrintSchedule[]>()
  for (const item of rows.value) {
    const key = dayKey(item.startsAt)
    byDay.set(key, [...(byDay.get(key) ?? []), item])
  }
  return [...byDay]
    .sort(([left], [right]) => left.localeCompare(right))
    .map(([key, items]) => {
      const bySlot = new Map<string, PrintSchedule[]>()
      for (const item of items) {
        const slot = `${item.startsAt}|${item.endsAt}`
        bySlot.set(slot, [...(bySlot.get(slot) ?? []), item])
      }
      const slots = [...bySlot]
        .sort(([left], [right]) => left.localeCompare(right))
        .map(([slotKey, slotItems], index): Slot => ({
          key: slotKey,
          number: index + 1,
          startsAt: slotItems[0].startsAt,
          endsAt: slotItems[0].endsAt,
          cells: grades.value.map((grade) => {
            const mine = slotItems.filter(
              (item) => gradeOfClassroom(item.classroomName ?? null) === grade,
            )
            const byTitle = new Map<string, Set<string>>()
            for (const item of mine) {
              const subject = subjectOf(item)
              byTitle.set(
                subject,
                (byTitle.get(subject) ?? new Set()).add(
                  classLabel(item.classroomName),
                ),
              )
            }
            const total = classesOfGrade.value.get(grade)?.size ?? 0
            return [...byTitle].map(([title, classes]) => ({
              title,
              classes: [...classes].sort((a, b) =>
                a.localeCompare(b, 'id', { numeric: true }),
              ),
              whole: classes.size >= total,
            }))
          }),
        }))
      return {
        key,
        label: formatPrintDate(items[0].startsAt),
        slots,
      }
    })
})
</script>

<template>
  <section class="print-room exam-schedule">
    <div class="print-sheet space-y-1">
      <LetterheadKop />
      <div class="space-y-3">
        <div class="text-center">
          <p class="doc-title">Jadwal Ujian</p>
          <p class="doc-subtitle">{{ header.title }}</p>
          <p class="doc-subtitle">{{ header.period }}</p>
        </div>
        <table class="exam-grid">
          <thead>
            <tr>
              <th class="col-day">Hari, tanggal</th>
              <th class="col-time">Waktu</th>
              <th
                v-for="grade in grades"
                :key="grade"
              >
                {{ grade }}
              </th>
            </tr>
          </thead>
          <tbody
            v-for="day in days"
            :key="day.key"
          >
            <tr
              v-for="(slot, slotIndex) in day.slots"
              :key="slot.key"
            >
              <td
                v-if="slotIndex === 0"
                :rowspan="day.slots.length"
                class="col-day"
              >
                {{ day.label }}
              </td>
              <td class="col-time">
                <span class="time-line">
                  Mulai {{ formatPrintTime(slot.startsAt) }}
                </span>
                <span class="time-line">
                  Selesai {{ formatPrintTime(slot.endsAt) }}
                </span>
              </td>
              <td
                v-for="(cell, index) in slot.cells"
                :key="index"
              >
                <template v-if="cell.length === 0">-</template>
                <p
                  v-for="entry in cell"
                  :key="entry.title"
                  class="entry"
                >
                  <span class="entry-title">{{ entry.title }}</span>
                  <span
                    v-if="!entry.whole"
                    class="entry-classes"
                  >
                    ({{ entry.classes.join(', ') }})
                  </span>
                </p>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </section>
</template>

<style scoped src="./exam-schedule.css" />
