<script setup lang="ts">
import { PageCard } from '@mts241alikhlash/ui'
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import RdmAccountSection from '../components/RdmAccountSection.vue'
import RdmMappingSection from '../components/RdmMappingSection.vue'

const { can } = useRoleGuard()
const canRdm = computed(() => can('assessment-items.rdm'))
const canReadSettings = computed(() => can('assessment-settings.read'))
</script>

<template>
  <PageCard title="Konfigurasi RDM">
    <RdmAccountSection v-if="canRdm" />
    <RdmMappingSection v-if="canReadSettings" />
  </PageCard>
</template>
