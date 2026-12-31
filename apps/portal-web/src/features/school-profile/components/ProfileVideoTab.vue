<script setup lang="ts">
import ProfileTextField from './ProfileTextField.vue'

defineOptions({ inheritAttrs: false })

defineProps<{ disabled: boolean }>()
</script>

<template>
  <div class="space-y-3">
    <p class="text-xs text-muted-foreground">
      Satu video dari YouTube, tampil di halaman Profil. Kosongkan alamat dan
      judulnya bila videonya belum ada, maka bagian ini tidak tampil di situs.
    </p>
    <ProfileTextField
      name="video.address"
      label="Alamat Video YouTube"
      :max="300"
      optional
      :disabled="disabled"
    />
    <ProfileTextField
      name="video.title"
      label="Judul Video"
      :max="100"
      optional
      :disabled="disabled"
    />
  </div>
</template>
