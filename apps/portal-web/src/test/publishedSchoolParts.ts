import { WORK_KINDS } from '@/features/work'
import {
  SAMPLE_CLUBS,
  SAMPLE_FACILITIES,
} from '@/features/school-profile/utils/activityExamples'
import { SAMPLE_LETTERS } from '@/features/school-profile/utils/letterExamples'
import { exampleDayActivities } from '@/features/school-profile/utils/profileExamples'
import type { EmployeeMessage, SchoolProfileFacility } from '@/features/landing'

export const activities = exampleDayActivities()
export const clubs = SAMPLE_CLUBS
export const letters = SAMPLE_LETTERS
export const facilities = SAMPLE_FACILITIES.map(
  ({ id, name, text }): SchoolProfileFacility => ({
    building: id.toUpperCase() as SchoolProfileFacility['building'],
    name,
    text,
  }),
)
export const milestones = Array.from({ length: 5 }, (_, index) => ({
  year: String(2000 + index),
  title: `Tahap ${index + 1}`,
  text: 'Kegiatan dimulai.',
}))
export const graduates = ['Sains', 'Bahasa'].map((interest) => ({
  name: `Pilihan ${interest}`,
  interest,
  text: 'Belajar lebih lanjut.',
  schools: [],
}))
export const messages = (['LEADERSHIP', 'LEADERSHIP', 'EDUCATOR'] as const).map(
  (group, index): EmployeeMessage => ({
    id: String(index),
    name: `Pegawai ${index + 1}`,
    position: `Jabatan ${index + 1}`,
    group,
    message: 'Tetap giat belajar.',
  }),
)
export const workCounts = WORK_KINDS.map((kind) => ({ kind, total: 1 }))
