<script setup lang="ts">
import { computed } from 'vue'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import type { AdminSchoolProfile } from '../types'

const props = defineProps<{
  profile: AdminSchoolProfile
  canUpdate: boolean
  dirty: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  discard: []
  publish: []
}>()

const publishedLabel = computed(() => {
  const iso = props.profile.publishedAt
  if (!iso) return 'Belum pernah diterbitkan'
  const parsed = new Date(iso)
  if (Number.isNaN(parsed.getTime())) return `Terakhir terbit ${iso}`
  return `Terakhir terbit ${new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(parsed)}`
})

const badgeVariant = computed(() => {
  if (props.profile.hasUnpublishedChanges) return 'warning'
  if (props.profile.publishedAt) return 'success'
  return 'secondary'
})

const badgeLabel = computed(() => {
  if (props.profile.hasUnpublishedChanges) {
    return 'Ada perubahan belum diterbitkan'
  }
  if (props.profile.publishedAt) return 'Sudah terbit'
  return 'Isi bawaan'
})
</script>

<template>
  <div
    data-test="profile-status"
    class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/30 p-4"
  >
    <div class="space-y-1">
      <Badge :variant="badgeVariant">{{ badgeLabel }}</Badge>
      <p class="text-xs text-muted-foreground">{{ publishedLabel }}</p>
      <p
        v-if="canUpdate && dirty"
        class="text-xs text-warning"
      >
        Simpan draf terlebih dahulu sebelum menerbitkan.
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <Button
        type="button"
        variant="outline"
        :disabled="!canUpdate || !profile.hasUnpublishedChanges || busy"
        @click="emit('discard')"
      >
        Buang perubahan
      </Button>
      <Button
        type="button"
        :disabled="
          !canUpdate || !profile.hasUnpublishedChanges || dirty || busy
        "
        @click="emit('publish')"
      >
        Terbitkan
      </Button>
    </div>
  </div>
</template>
