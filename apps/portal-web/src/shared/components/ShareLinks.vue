<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Link2, MessageCircle, Share2 } from '@lucide/vue'
import { computed, ref } from 'vue'
import { copyText } from '@/shared/utils/copyText'

const props = defineProps<{ title: string }>()

const notice = ref('')
const canShare = typeof navigator.share === 'function'
const whatsAppUrl = computed(
  () =>
    `https://wa.me/?text=${encodeURIComponent(`${props.title}\n${pageAddress()}`)}`,
)

function pageAddress(): string {
  return `${window.location.origin}${window.location.pathname}`
}

async function share() {
  try {
    await navigator.share({ title: props.title, url: pageAddress() })
  } catch {
    return
  }
}

async function copy() {
  notice.value = (await copyText(pageAddress()))
    ? 'Tautan tersalin.'
    : 'Tautan belum bisa disalin dari browser ini.'
}
</script>

<template>
  <div class="flex flex-wrap items-center gap-3.5 rule-above pt-4">
    <span class="mr-2 text-sm font-medium">Bagikan</span>
    <Button
      v-if="canShare"
      variant="outline"
      @click="share"
    >
      <Share2 />
      Pilih aplikasi
    </Button>
    <Button
      as="a"
      variant="outline"
      :href="whatsAppUrl"
      target="_blank"
      rel="noopener noreferrer"
    >
      <MessageCircle />
      WhatsApp
    </Button>
    <Button
      variant="outline"
      @click="copy"
    >
      <Link2 />
      Salin tautan
    </Button>
    <span
      role="status"
      class="text-sm text-muted-foreground"
      >{{ notice }}</span
    >
  </div>
</template>
