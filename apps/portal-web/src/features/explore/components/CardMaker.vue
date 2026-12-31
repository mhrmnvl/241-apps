<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import TextField from '@/shared/components/TextField.vue'
import { CARD_THEMES } from '../data/cardThemes'
import { saveDrawing } from '../utils/saveDrawing'
import NameCard from './NameCard.vue'
import ThemePicker from './ThemePicker.vue'

defineProps<{ hasBadge: boolean }>()

const emit = defineEmits<{ done: [] }>()

const name = ref('')
const dream = ref('')
const themeName = ref(CARD_THEMES[0]?.name ?? '')
const cardRef = ref<InstanceType<typeof NameCard> | null>(null)
const notice = ref('')

const theme = computed(() =>
  CARD_THEMES.find((item) => item.name === themeName.value),
)

async function save() {
  if (!name.value.trim()) {
    notice.value = 'Tulis dulu namamu.'
    return
  }
  const drawing = cardRef.value?.drawingRef
  if (!drawing) return
  try {
    await saveDrawing(drawing, 'kartu-241.png')
    notice.value = 'Kartu tersimpan di perangkatmu.'
    emit('done')
  } catch {
    notice.value = 'Kartu belum bisa disimpan dari browser ini.'
  }
}
</script>

<template>
  <article
    class="card-maker"
    aria-labelledby="card-title"
  >
    <form
      class="card-form"
      @submit.prevent="save"
    >
      <h3
        id="card-title"
        class="tool-title"
      >
        Kartu namamu
      </h3>
      <p class="tool-lead">
        Nama dan cita-citamu tidak dikirim ke mana pun. Kartunya dibuat di
        perangkatmu.
      </p>
      <TextField
        v-model="name"
        label="Nama panggilan"
        maxlength="20"
        autocomplete="off"
      />
      <TextField
        v-model="dream"
        label="Cita-cita"
        maxlength="24"
        autocomplete="off"
        placeholder="Misalnya dokter hewan"
      />
      <ThemePicker v-model="themeName" />
      <NameCard
        v-if="theme"
        ref="cardRef"
        :name="name"
        :dream="dream"
        :theme="theme"
        :has-badge="hasBadge"
      />
      <Button type="submit"> Simpan kartu </Button>
      <p
        class="tool-note"
        role="status"
      >
        {{ notice }}
      </p>
    </form>
    <ChoiceArrow
      :choice="themeName"
      from="[aria-pressed='true']"
      to=".name-card"
    />
  </article>
</template>
