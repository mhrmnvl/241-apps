<script setup lang="ts">
import { computed } from 'vue'
import type { SchoolLiveSnapshot } from '../types'
import SnapshotSummaryCard from './SnapshotSummaryCard.vue'

const props = defineProps<{
  snapshot: SchoolLiveSnapshot
}>()

const syncedAtLabel = computed(() => {
  const date = new Date(props.snapshot.syncedAt)
  if (Number.isNaN(date.getTime())) return props.snapshot.syncedAt
  return new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(date)
})

const identityRows = computed(() => {
  const id = props.snapshot.identity
  if (!id) return null
  const statusText =
    id.status === 'PRIVATE' ? 'Swasta' : id.status === 'PUBLIC' ? 'Negeri' : '-'
  return [
    { label: 'Nama Satuan', value: id.name },
    {
      label: 'NSM / NPSN',
      value: `${id.nsm ?? '-'} / ${id.npsn ?? '-'}`,
      tabular: true,
    },
    {
      label: 'Status / Jenjang',
      value: `${statusText} / ${id.typeName ?? '-'}`,
    },
    {
      label: 'Telepon / Email',
      value: `${id.phone ?? '-'} · ${id.email ?? '-'}`,
    },
  ]
})

const academicRows = computed(() => {
  const ac = props.snapshot.academic
  if (!ac) return null
  return [
    {
      label: 'Tahun Ajaran Aktif',
      value: ac.academicYear?.name ?? '-',
      tabular: true,
    },
    {
      label: 'Kurikulum',
      value: ac.curricula.length > 0 ? ac.curricula.join(', ') : '-',
    },
    {
      label: 'Rombel / Mata Pelajaran',
      value: `${ac.classroomCount} rombel / ${ac.subjectCount} mapel`,
      tabular: true,
    },
    {
      label: 'Ekstrakurikuler',
      value: `${ac.extracurriculars.length} kegiatan`,
      tabular: true,
    },
  ]
})

const hrRows = computed(() => {
  const hr = props.snapshot.hr
  if (!hr) return null
  return [
    { label: 'Total Pegawai', value: String(hr.totalEmployees), tabular: true },
    {
      label: 'Guru Pendidik / Tenaga Kependidikan',
      value: `${hr.teacherCount} / ${hr.staffCount}`,
      tabular: true,
    },
    {
      label: 'Pimpinan Madrasah',
      value:
        hr.leadership.length > 0
          ? hr.leadership
              .map(
                (member) =>
                  `${member.name ?? 'Pimpinan'} (${member.positionName})`,
              )
              .join(', ')
          : '-',
    },
  ]
})

const studentRows = computed(() => {
  const st = props.snapshot.student
  if (!st) return null
  return [
    {
      label: 'Santri Aktif',
      value: String(st.activeStudentCount),
      tabular: true,
    },
    {
      label: 'Alumni / Lulus',
      value: String(st.graduatedStudentCount),
      tabular: true,
    },
  ]
})
</script>

<template>
  <div class="space-y-4">
    <p class="text-xs text-muted-foreground">
      Ringkasan berikut ditarik otomatis dari layanan internal madrasah
      (terakhir sinkron: {{ syncedAtLabel }}) dan bersifat baca-saja di sini.
    </p>

    <div class="grid gap-4 md:grid-cols-2">
      <SnapshotSummaryCard
        title="Identitas Madrasah"
        empty-message="Data layanan identitas sedang tidak tersedia."
        source-hint="Ubah melalui aplikasi Administrasi (admin-web)."
        :rows="identityRows"
      />
      <SnapshotSummaryCard
        title="Akademik & Kurikulum"
        empty-message="Data layanan akademik sedang tidak tersedia."
        source-hint="Ubah melalui aplikasi Akademik (academic-web)."
        :rows="academicRows"
      />
      <SnapshotSummaryCard
        title="Kepegawaian & Pimpinan"
        empty-message="Data layanan kepegawaian sedang tidak tersedia."
        source-hint="Ubah melalui aplikasi Kepegawaian (hr-web)."
        :rows="hrRows"
      />
      <SnapshotSummaryCard
        title="Kesantrian"
        empty-message="Data layanan kesantrian sedang tidak tersedia."
        source-hint="Ubah melalui modul Kesantrian pada aplikasi Akademik (academic-web / student)."
        :rows="studentRows"
      />
    </div>
  </div>
</template>
