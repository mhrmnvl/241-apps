<script setup lang="ts">
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import classrooms from '../assets/coretan-campus-classrooms.svg'
import field from '../assets/coretan-campus-field.svg'
import library from '../assets/coretan-campus-library.svg'
import mosque from '../assets/coretan-campus-mosque.svg'
import type { questionChannels } from '../utils/questionLinks'
import ChannelButtons from './ChannelButtons.vue'

defineProps<{ channels: ReturnType<typeof questionChannels> }>()

const DRAWINGS = [classrooms, mosque, library, field]
</script>

<template>
  <Card class="visit-ticket">
    <CardContent class="visit-invitation">
      <div class="visit-campus">
        <img
          v-for="drawing in DRAWINGS"
          :key="drawing"
          :src="drawing"
          alt=""
          width="160"
          height="104"
        />
      </div>
      <div class="visit-invitation-text">
        <h3>Datang dan lihat langsung</h3>
        <template v-if="channels.length">
          <p>Kirim pesan dulu, lalu madrasah mengabari hari dan jamnya.</p>
          <ChannelButtons :channels="channels" />
        </template>
        <p v-else>
          Nomor dan email madrasah belum diisi, jadi pesan belum bisa dikirim.
        </p>
      </div>
    </CardContent>
  </Card>
</template>
