<script setup lang="ts">
import { computed } from 'vue'
import type {
  SchoolAcademicSnapshot,
  SchoolEmployeeSnapshot,
  SchoolIdentitySnapshot,
} from '../types'

const props = withDefaults(
  defineProps<{
    identity?: SchoolIdentitySnapshot | null
    academic?: SchoolAcademicSnapshot | null
    employee?: SchoolEmployeeSnapshot | null
    serviceHours?: string | null
  }>(),
  {
    identity: null,
    academic: null,
    employee: null,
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

const leadershipList = computed(() => props.employee?.leadership ?? [])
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

    <div
      v-if="leadershipList.length > 0"
      class="leadership-card"
    >
      <h3 class="card-heading">Pimpinan Madrasah</h3>
      <ul class="leadership-list">
        <li
          v-for="member in leadershipList"
          :key="`${member.userId}-${member.positionName}`"
          class="leadership-item"
        >
          <span class="leadership-name">
            {{ member.name ?? 'Pimpinan Madrasah' }}
          </span>
          <span class="leadership-role">{{ member.positionName }}</span>
        </li>
      </ul>
    </div>
  </div>
</template>
