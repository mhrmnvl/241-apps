<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { CardHeader, CardTitle } from '@mts241alikhlash/ui/card'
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
  <CardHeader standard>
    <CardTitle size="lg">Daftar Ulang</CardTitle>
    <Button
      v-if="canCompose && currentYear"
      data-test="open-nis-manage"
      class="shrink-0"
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
  </CardHeader>
</template>
