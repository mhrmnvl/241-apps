<script setup lang="ts">
import certificate from '../assets/coretan-certificate.svg'
import medal from '../assets/coretan-medal.svg'
import cup from '../assets/coretan-trophy.svg'
import type { Achievement } from '../data/sampleActivities'

defineProps<{ kind: Achievement['kind'] }>()
const illustrations = { cup, medal, certificate }
</script>

<template>
  <img
    :src="illustrations[kind]"
    class="trophy-icon"
    alt=""
    width="140"
    height="132"
    loading="lazy"
  />
</template>
