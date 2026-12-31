<script setup lang="ts">
import { computed } from 'vue'
import type {
  SchoolAcademicSnapshot,
  SchoolIdentitySnapshot,
  SchoolLeadershipMember,
} from '../types'

const props = withDefaults(
  defineProps<{
    identity?: SchoolIdentitySnapshot | null
    academic?: SchoolAcademicSnapshot | null
    leadership?: SchoolLeadershipMember[]
    serviceHours?: string | null
  }>(),
  {
    identity: null,
    academic: null,
    leadership: () => [],
    serviceHours: null,
  },
)

const statusLabel = computed(() => {
  if (props.identity?.status === 'PRIVATE') return 'Swasta'
  if (props.identity?.status === 'PUBLIC') return 'Negeri'
  return null
})

const identityRows = computed(() => {
  const rows: { label: string; value: string }[] = [
    {
      label: 'Nama Satuan',
      value: props.identity?.name ?? 'MTs Persis 241 Al-Ikhlash',
    },
  ]
  if (props.identity?.nsm) {
    rows.push({ label: 'NSM', value: props.identity.nsm })
  }
  if (props.identity?.npsn) {
    rows.push({ label: 'NPSN', value: props.identity.npsn })
  }
  if (statusLabel.value) {
    rows.push({ label: 'Status', value: statusLabel.value })
  }
  if (props.identity?.typeName) {
    rows.push({ label: 'Jenjang', value: props.identity.typeName })
  }
  const head = props.leadership.find(
    ({ positionName }) => positionName === 'Kepala Madrasah',
  )
  if (head?.name) {
    rows.push({ label: 'Kepala Madrasah', value: head.name })
  }
  if (props.identity?.address) {
    rows.push({ label: 'Alamat', value: props.identity.address })
  }
  if (props.academic?.academicYear?.name) {
    rows.push({
      label: 'Tahun Ajaran',
      value: props.academic.academicYear.name,
    })
  }
  if (props.academic && props.academic.curricula.length > 0) {
    rows.push({
      label: 'Kurikulum',
      value: props.academic.curricula.join(', '),
    })
  }
  if (props.serviceHours) {
    rows.push({ label: 'Jam Layanan', value: props.serviceHours })
  }
  return rows
})
</script>

<template>
  <div class="profile-left-col">
    <div class="identity-card">
      <h3 class="card-heading">Identitas Resmi Madrasah</h3>
      <dl class="identity-list">
        <div
          v-for="row in identityRows"
          :key="row.label"
          class="identity-row"
        >
          <dt>{{ row.label }}</dt>
          <dd>{{ row.value }}</dd>
        </div>
      </dl>
    </div>
  </div>
</template>
