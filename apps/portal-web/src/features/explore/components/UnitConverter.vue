<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { convertUnit, MEASURES } from '../utils/unitConversion'

const emit = defineEmits<{ done: [] }>()

const measureName = ref(MEASURES[0]?.name ?? '')
const value = ref<number | ''>(1)
const from = ref('km')
const to = ref('m')

const units = computed(() =>
  (MEASURES.find(({ name }) => name === measureName.value)?.units ?? []).map(
    ({ label }) => ({ value: label, label }),
  ),
)
const result = computed(() =>
  value.value === '' ? null : convertUnit(value.value, from.value, to.value),
)

function choose(name: string) {
  measureName.value = name
  from.value = units.value.at(-1)?.value ?? ''
  to.value = units.value[0]?.value ?? ''
}
</script>

<template>
  <ToolCard title="Ubah satuan">
    <div class="explorer-tabs sliding-row">
      <Button
        v-for="{ name } in MEASURES"
        :key="name"
        :variant="name === measureName ? 'default' : 'outline'"
        type="button"
        :aria-pressed="name === measureName"
        @click="choose(name)"
      >
        {{ name }}
      </Button>
      <RowHints />
    </div>
    <div class="converter">
      <TextField
        v-model.number="value"
        label="Angka yang diubah"
        type="number"
        step="any"
        @change="emit('done')"
      />
      <SelectFilter
        v-model="from"
        class="w-full min-w-0"
        label="Dari satuan"
        :options="units"
      />
      <SelectFilter
        v-model="to"
        class="w-full min-w-0"
        label="Ke satuan"
        :options="units"
      />
    </div>
    <p
      class="plan-result converter-result"
      role="status"
    >
      {{
        result === null
          ? 'Tulis angkanya dulu.'
          : `${formatNumber(result, 8)} ${to}`
      }}
    </p>
    <ChoiceArrow
      :choice="measureName"
      from="[aria-pressed='true']"
      to=".converter > :first-child label"
    />
  </ToolCard>
</template>
