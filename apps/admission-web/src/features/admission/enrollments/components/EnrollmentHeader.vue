<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { EnrollmentYearDto } from '../types'

defineProps<{
  canCompose: boolean
  currentYear: EnrollmentYearDto | null
  syncPending: number
}>()

const emit = defineEmits<{
  openNisManage: []
}>()
</script>

<template>
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-xl font-semibold">Daftar Ulang</h1>
      <p class="text-sm text-muted-foreground">
        Susun NIS dan proses pendaftar yang diterima menjadi santri.
      </p>
    </div>
    <Button
      v-if="canCompose && currentYear"
      data-test="open-nis-manage"
      variant="outline"
      @click="emit('openNisManage')"
    >
      Penomoran NIS
      <Badge
        v-if="currentYear.locked"
        variant="secondary"
        class="ml-1.5"
      >
        Dikunci
      </Badge>
      <Badge
        v-else-if="syncPending > 0"
        variant="destructive"
        class="ml-1.5"
      >
        {{ syncPending }} tertunda
      </Badge>
    </Button>
  </div>
</template>
