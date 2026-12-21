<script setup lang="ts">
import { computed } from 'vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import RdmAccountSection from '../components/RdmAccountSection.vue'

const { can } = useRoleGuard()
const canRdm = computed(() => can('assessment-items.rdm'))
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle
          size="lg"
          class="truncate"
        >
          Konfigurasi RDM
        </CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex-1 space-y-4 overflow-auto"
      >
        <RdmAccountSection v-if="canRdm" />
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
