<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import RdmAccountSection from '../components/RdmAccountSection.vue'

const { can } = useRoleGuard()
const canRdm = computed(() => can('assessment-items.rdm'))
</script>

<template>
  <PageCard title="Konfigurasi RDM">
    <RdmAccountSection v-if="canRdm" />
  </PageCard>
</template>
