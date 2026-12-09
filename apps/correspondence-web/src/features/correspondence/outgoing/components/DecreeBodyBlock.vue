<script setup lang="ts">
import type { DecreeSections } from '@/features/correspondence/templates/types'

defineProps<{
  letterNumber?: string | null
  subject: string
  decreeSections?: DecreeSections | null
}>()

function letterIndex(index: number): string {
  const code = 97 + index
  return code <= 122 ? `${String.fromCharCode(code)}.` : `${index + 1}.`
}
</script>

<template>
  <div class="letter-decree-heading">
    <p class="letter-decree-title">
      {{ decreeSections?.headerTitle || 'SURAT KEPUTUSAN KEPALA MADRASAH' }}
    </p>
    <p class="letter-decree-number tabular-nums">
      Nomor: {{ letterNumber || '-' }}
    </p>
    <p class="letter-decree-tentang">TENTANG</p>
    <p class="letter-decree-about">
      {{ decreeSections?.aboutTitle || subject }}
    </p>
  </div>

  <div class="letter-decree-sections">
    <div
      v-if="decreeSections?.considering?.length"
      class="letter-decree-row"
    >
      <span class="letter-decree-key">MENIMBANG</span>
      <span class="letter-decree-colon">:</span>
      <div class="letter-decree-list">
        <div
          v-for="(item, index) in decreeSections.considering"
          :key="`considering-${index}`"
          class="letter-decree-item"
        >
          <span class="letter-decree-idx">{{ letterIndex(index) }}</span>
          <span>{{ item }}</span>
        </div>
      </div>
    </div>

    <div
      v-if="decreeSections?.recalling?.length"
      class="letter-decree-row"
    >
      <span class="letter-decree-key">MENGINGAT</span>
      <span class="letter-decree-colon">:</span>
      <div class="letter-decree-list">
        <div
          v-for="(item, index) in decreeSections.recalling"
          :key="`recalling-${index}`"
          class="letter-decree-item"
        >
          <span class="letter-decree-idx">{{ index + 1 }}.</span>
          <span>{{ item }}</span>
        </div>
      </div>
    </div>

    <div
      v-if="decreeSections?.noticing?.length"
      class="letter-decree-row"
    >
      <span class="letter-decree-key">MEMPERHATIKAN</span>
      <span class="letter-decree-colon">:</span>
      <div class="letter-decree-list">
        <div
          v-for="(item, index) in decreeSections.noticing"
          :key="`noticing-${index}`"
          class="letter-decree-item"
        >
          <span class="letter-decree-idx">{{ index + 1 }}.</span>
          <span>{{ item }}</span>
        </div>
      </div>
    </div>

    <p class="letter-decree-decide">MEMUTUSKAN</p>

    <div class="letter-decree-row">
      <span class="letter-decree-key">MENETAPKAN</span>
      <span class="letter-decree-colon">:</span>
      <div class="letter-decree-list">
        <div
          v-for="(decision, index) in decreeSections?.decisions ?? []"
          :key="`decision-${index}`"
          class="letter-decree-decision"
        >
          <span class="letter-decree-ordinal">{{ decision.ordinal }}</span>
          <span class="letter-decree-decision-sep">:</span>
          <span>{{ decision.content }}</span>
        </div>
      </div>
    </div>
  </div>
</template>
