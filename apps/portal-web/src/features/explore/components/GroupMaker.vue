<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, ref } from 'vue'
import RangeField from '@/shared/components/RangeField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { makeGroups, readNames } from '../utils/classGroups'

const emit = defineEmits<{ done: [] }>()

const text = ref('')
const count = ref(4)
const groups = ref<string[][]>([])
const chosen = ref('')
const names = computed(() => readNames(text.value))

function divide() {
  chosen.value = ''
  groups.value = makeGroups(names.value, count.value)
  emit('done')
}

function chooseOne() {
  groups.value = []
  chosen.value =
    names.value[Math.floor(Math.random() * names.value.length)] ?? ''
}
</script>

<template>
  <ToolCard title="Bagi kelompok">
    <FloatingLabelField
      label="Nama, satu per baris"
      for="group-names"
      :floating="text !== ''"
      class="w-full"
    >
      <Textarea
        id="group-names"
        v-model="text"
        class="min-h-36"
        maxlength="2000"
        autocomplete="off"
      />
    </FloatingLabelField>
    <RangeField
      v-model="count"
      :label="`${count} kelompok`"
      :min="2"
      :max="10"
    />
    <div class="tool-actions">
      <Button
        type="button"
        :disabled="names.length < 2"
        @click="divide"
      >
        Bagi {{ names.length }} nama
      </Button>
      <Button
        variant="outline"
        type="button"
        :disabled="names.length < 2"
        @click="chooseOne"
      >
        Pilih satu orang
      </Button>
    </div>
    <div
      class="group-result"
      role="status"
    >
      <p
        v-if="chosen"
        class="plan-result"
      >
        {{ chosen }}
      </p>
      <ol
        v-else-if="groups.length"
        class="groups"
      >
        <li
          v-for="(group, index) in groups"
          :key="index"
          class="gate-chip"
        >
          <strong>Kelompok {{ index + 1 }}</strong>
          {{ group.join(', ') }}
        </li>
      </ol>
      <p
        v-else
        class="tool-note"
      >
        Nama tidak disimpan dan tidak dikirim ke mana pun.
      </p>
    </div>
  </ToolCard>
</template>
