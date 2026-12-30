<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, nextTick, reactive, ref } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { questionChannels } from '../utils/questionLinks'
import ChannelButtons from './ChannelButtons.vue'

const props = defineProps<{
  phone: string | null
  email: string | null
}>()

const TOPICS = [
  'Pendaftaran siswa baru',
  'Kegiatan belajar',
  'Ekstrakurikuler',
  'Kunjungan ke madrasah',
  'Hal lain',
].map((topic) => ({ value: topic, label: topic }))

const question = reactive({
  name: '',
  topic: TOPICS[0]?.value ?? '',
  message: '',
})
const isMissing = ref(false)

const channels = computed(() =>
  questionChannels(props.phone, props.email, question),
)

async function checkMessage(event: MouseEvent) {
  isMissing.value = !question.message.trim()
  if (!isMissing.value) return
  event.preventDefault()
  await nextTick()
  document.getElementById('ask-message')?.focus()
}
</script>

<template>
  <ToolCard title="Belum ketemu jawabannya?">
    <p class="ask-lead">
      Tulis di sini, lalu kirim dari aplikasi pesanmu sendiri. Halaman ini tidak
      menyimpan isinya.
    </p>
    <form
      class="grid w-full gap-3"
      @submit.prevent
    >
      <TextField
        v-model="question.name"
        label="Nama (boleh kosong)"
        autocomplete="name"
        maxlength="80"
      />
      <SelectFilter
        v-model="question.topic"
        class="w-full"
        label="Tentang"
        :options="TOPICS"
      />
      <FloatingLabelField
        label="Pertanyaan"
        for="ask-message"
        :floating="question.message !== ''"
        :error="isMissing ? 'Tulis dulu pertanyaannya.' : undefined"
      >
        <Textarea
          id="ask-message"
          v-model="question.message"
          class="min-h-28"
          maxlength="1000"
          :aria-invalid="isMissing"
          :aria-describedby="isMissing ? 'ask-message-error' : undefined"
          @update:model-value="isMissing = false"
        />
      </FloatingLabelField>
      <ChannelButtons
        v-if="channels.length"
        :channels="channels"
        @choose="checkMessage"
      />
      <p
        v-else
        class="ask-lead"
      >
        Nomor dan email madrasah belum diisi, jadi pertanyaan belum bisa
        dikirim.
      </p>
    </form>
  </ToolCard>
</template>
