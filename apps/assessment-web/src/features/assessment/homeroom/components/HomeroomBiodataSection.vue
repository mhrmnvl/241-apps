<script setup lang="ts">
import { computed } from 'vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { HomeroomStudentDto, StudentBiodataDto } from '../types'

const props = defineProps<{
  student: HomeroomStudentDto
  studentNisn: string | null
  biodata: StudentBiodataDto | null
}>()

const MISSING = 'Belum diisi'

const filled = (value: string | number | null | undefined) =>
  value === null || value === undefined || value === ''
    ? MISSING
    : String(value)

const dateText = (value: string | null | undefined) =>
  value
    ? new Date(value).toLocaleDateString('id-ID', {
        day: 'numeric',
        month: 'long',
        year: 'numeric',
        timeZone: 'UTC',
      })
    : MISSING

const detailGroups = computed(() => {
  const bio = props.biodata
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
          v-for="[label, value, wide] in group.rows"
          :key="label"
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
