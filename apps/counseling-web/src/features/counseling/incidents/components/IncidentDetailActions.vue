<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { FilePlus2, Pencil, Printer } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import type { IncidentDetail } from '../types'

defineProps<{
  incident: IncidentDetail
  canUpdate: boolean
  canCreateLetter: boolean
}>()

const emit = defineEmits<{
  openSlip: []
  openEdit: []
}>()
</script>

<template>
  <div class="flex flex-wrap items-center gap-2">
    <Button
      v-if="incident.kind === 'TARDINESS'"
      type="button"
      variant="outline"
      data-testid="open-slip-button"
      @click="emit('openSlip')"
    >
      <Printer aria-hidden="true" />
      Cetak Slip Masuk
    </Button>
    <Button
      v-if="canUpdate"
      type="button"
      variant="outline"
      data-testid="edit-incident-button"
      @click="emit('openEdit')"
    >
      <Pencil aria-hidden="true" />
      Ubah
    </Button>
    <Button
      v-if="canCreateLetter"
      as-child
      data-testid="create-incident-letter"
    >
      <RouterLink
        :to="{
          path: '/letters/create',
          query: {
            incidentId: incident.id,
            studentId: incident.studentId,
          },
        }"
      >
        <FilePlus2 aria-hidden="true" />
        Buat Surat Terkait
      </RouterLink>
    </Button>
  </div>
</template>
