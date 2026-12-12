<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import type { PaymentQueueStatus } from '../types'

defineProps<{
  counts: { pending: number; verified: number; rejected: number }
}>()

const status = defineModel<PaymentQueueStatus>({ required: true })
</script>

<template>
  <Tabs
    :model-value="status"
    @update:model-value="status = $event as PaymentQueueStatus"
  >
    <TabsList>
      <TabsTrigger value="PENDING">
        Menunggu <Badge variant="secondary">{{ counts.pending }}</Badge>
      </TabsTrigger>
      <TabsTrigger value="REJECTED">
        Ditolak <Badge variant="secondary">{{ counts.rejected }}</Badge>
      </TabsTrigger>
      <TabsTrigger value="VERIFIED">
        Terverifikasi <Badge variant="secondary">{{ counts.verified }}</Badge>
      </TabsTrigger>
    </TabsList>
  </Tabs>
</template>
