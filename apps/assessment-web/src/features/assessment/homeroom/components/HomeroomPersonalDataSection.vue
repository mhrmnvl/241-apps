<script setup lang="ts">
import { PARENT_RELATION_LABELS } from '@mts241alikhlash/web-shared/constants/labels'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { HomeroomStudentDto, StudentPersonalDataDto } from '../types'

const props = defineProps<{
  student: HomeroomStudentDto
  studentNisn: string | null
  personalData: StudentPersonalDataDto | null
}>()

const MISSING = 'Belum diisi'

const filled = (value: string | number | null | undefined) =>
  value === null || value === undefined || value === ''
    ? MISSING
    : String(value)

const relationLabels: Record<string, string> = PARENT_RELATION_LABELS

const dateText = (value: string | null | undefined) =>
  value ? formatDate(value, 'long') : MISSING

const contactRows = computed(() => {
  const contacts = props.student.parentContacts
  if (contacts.length === 0)
    return [['Telepon Orang Tua', MISSING, false]] as const
  return contacts.map(
    ({ relation, name, phone }) =>
      [
        `Telepon ${relationLabels[relation] ?? relation}`,
        `${phone} (${name})`,
        false,
      ] as const,
  )
})

const detailGroups = computed(() => {
  const bio = props.personalData
  const birth = [
    bio?.birthPlace,
    bio?.birthDate ? dateText(bio.birthDate) : null,
  ]
    .filter(Boolean)
    .join(', ')

  return [
    {
      title: 'Identitas Peserta Didik',
      rows: [
        ['Nama', props.student.studentName ?? '-', false],
        ['NIS', filled(props.student.studentNis), false],
        ['NISN', filled(props.studentNisn ?? props.student.studentNisn), false],
        ['Tempat, Tanggal Lahir', filled(birth), false],
        ['Jenis Kelamin', filled(bio?.gender), false],
        ['Agama', filled(bio?.religion), false],
        ['Status dalam Keluarga', filled(bio?.familyStatus), false],
        ['Anak ke', filled(bio?.childOrder), false],
        ['Nomor Telepon/HP', filled(bio?.phone), false],
        ['Sekolah Asal', filled(bio?.previousSchool), false],
        ['Diterima di Kelas', filled(bio?.admittedGrade), false],
        ['Diterima pada Tanggal', dateText(bio?.admittedAt), false],
        ['Alamat', filled(bio?.address), true],
      ] as const,
    },
    {
      title: 'Orang Tua dan Wali',
      rows: [
        ['Nama Ayah', filled(bio?.fatherName), false],
        ['Nama Ibu', filled(bio?.motherName), false],
        ['Nama Wali', filled(bio?.guardianName), false],
        ['Pekerjaan Ayah', filled(bio?.fatherJob), false],
        ['Pekerjaan Ibu', filled(bio?.motherJob), false],
        ['Pekerjaan Wali', filled(bio?.guardianJob), false],
        ...contactRows.value,
        ['Alamat Orang Tua', filled(bio?.parentAddress), true],
        ['Alamat Wali', filled(bio?.guardianAddress), true],
      ] as const,
    },
  ]
})
</script>

<template>
  <Card
    v-for="group in detailGroups"
    :key="group.title"
    gap="none"
    class="shrink-0"
  >
    <CardHeader standard>
      <CardTitle size="md">{{ group.title }}</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <dl class="grid gap-x-6 gap-y-3 sm:grid-cols-2 lg:grid-cols-3">
        <div
          v-for="([label, value, wide], index) in group.rows"
          :key="index"
          class="flex flex-col gap-0.5"
          :class="wide && 'sm:col-span-2 lg:col-span-3'"
        >
          <dt class="text-muted-foreground">{{ label }}</dt>
          <dd
            class="font-medium"
            :class="value === MISSING && 'text-warning'"
          >
            {{ value }}
          </dd>
        </div>
      </dl>
    </CardContent>
  </Card>
</template>
