<script setup lang="ts">
import { WEEKDAY_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { OUTFITS, WEEKDAYS } from '../schemas/sitePartFormSchemas'
import ProfileSelectField from './ProfileSelectField.vue'

defineOptions({ inheritAttrs: false })

defineProps<{ disabled: boolean }>()
</script>

<template>
  <div class="space-y-3">
    <p class="text-xs text-muted-foreground">
      Seragam apa yang dipakai di setiap hari. Tampil di halaman Siswa. Selama
      harinya belum diatur, situs hanya menampilkan seragamnya tanpa hari.
    </p>
    <div class="grid gap-3 sm:grid-cols-2">
      <ProfileSelectField
        v-for="(day, index) in WEEKDAYS"
        :key="day"
        :name="`uniforms[${index}]`"
        :label="WEEKDAY_NAMES[day % 7] ?? ''"
        :options="OUTFITS"
        optional
        :disabled="disabled"
      />
    </div>
  </div>
</template>
