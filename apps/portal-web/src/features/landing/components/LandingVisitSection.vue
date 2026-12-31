<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import {
  formatDate,
  formatWeekday,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import RangeField from '@/shared/components/RangeField.vue'
import TextField from '@/shared/components/TextField.vue'
import { useTodayWib } from '@/shared/composables/useTodayWib'
import type { SchoolProfileVisit } from '../types'
import { questionChannels } from '../utils/questionLinks'
import { dottedTime } from '../utils/schoolTimes'
import { visitDays } from '../utils/visitDays'
import ChannelButtons from './ChannelButtons.vue'
import LandingSectionHead from './LandingSectionHead.vue'
import VisitInvitation from './VisitInvitation.vue'

const props = withDefaults(
  defineProps<{
    visit?: SchoolProfileVisit | null
    phone: string | null
    email: string | null
  }>(),
  { visit: null },
)

const today = useTodayWib()
const days = computed(() => visitDays(today.value, props.visit?.days ?? [], 10))
const times = computed(() => (props.visit?.times ?? []).map(dottedTime))
const mostPeople = computed(() => props.visit?.maxPeople ?? 1)

const chosenDay = ref('')
const chosenTime = ref('')
const chosenPeople = ref(2)
const day = computed(
  () =>
    days.value.find((item) => item === chosenDay.value) ?? days.value[0] ?? '',
)
const time = computed(
  () =>
    times.value.find((item) => item === chosenTime.value) ??
    times.value[0] ??
    '',
)
const people = computed({
  get: () => Math.min(chosenPeople.value, mostPeople.value),
  set: (value) => (chosenPeople.value = value),
})
const lastChosen = ref<'day' | 'time'>('day')
const name = ref('')

const plan = computed(
  () =>
    `${formatWeekday(day.value)}, ${formatDate(day.value, 'long')} pukul ${time.value}, ${people.value} orang`,
)
const channels = computed(() =>
  questionChannels(props.phone, props.email, {
    name: name.value,
    topic: 'kunjungan ke madrasah',
    message: props.visit
      ? `Kami ingin datang ${plan.value}. Apakah waktunya bisa?`
      : 'Kami ingin melihat madrasah. Kapan kami bisa datang?',
  }),
)

function chooseDay(item: string) {
  chosenDay.value = item
  lastChosen.value = 'day'
}

function chooseTime(item: string) {
  chosenTime.value = item
  lastChosen.value = 'time'
}
</script>

<template>
  <section
    id="kunjungan"
    class="visit-section"
    :class="{ 'visit-section--invitation': !visit }"
    aria-labelledby="visit-heading"
  >
    <LandingSectionHead
      id="visit-heading"
      title="Kunjungan ke madrasah"
      :lead="
        visit
          ? 'Pilih waktunya, kirim, lalu tunggu kepastian dari madrasah.'
          : undefined
      "
    />
    <VisitInvitation
      v-if="!visit"
      :channels="channels"
    />
    <div
      v-else
      class="visit-layout"
    >
      <div class="visit-choices marker-panel marker-panel--white marker-frame">
        <fieldset class="visit-group">
          <legend>Hari</legend>
          <div class="visit-days sliding-row visit-day-choices">
            <button
              v-for="item in days"
              :key="item"
              type="button"
              class="visit-day"
              :aria-label="`${formatWeekday(item)}, ${formatDate(item, 'long')}`"
              :aria-pressed="item === day"
              @click="chooseDay(item)"
            >
              <span>{{ formatWeekday(item) }}</span>
              <strong>{{ Number(item.slice(8)) }}</strong>
            </button>
            <RowHints />
          </div>
        </fieldset>
        <fieldset class="visit-group">
          <legend>Jam</legend>
          <div class="explorer-tabs sliding-row visit-time-choices">
            <Button
              v-for="item in times"
              :key="item"
              class="marker-chip"
              variant="outline"
              type="button"
              :aria-pressed="item === time"
              @click="chooseTime(item)"
            >
              {{ item }}
            </Button>
            <RowHints />
          </div>
        </fieldset>
        <RangeField
          v-if="mostPeople > 1"
          v-model="people"
          :label="`Datang berapa orang: ${people}`"
          :min="1"
          :max="mostPeople"
        />
        <TextField
          v-model="name"
          label="Nama (boleh kosong)"
          autocomplete="name"
          maxlength="80"
        />
      </div>
      <Card class="visit-ticket">
        <CardContent>
          <p
            class="visit-plan"
            role="status"
          >
            {{ plan }}
          </p>
          <ChannelButtons
            v-if="channels.length"
            :channels="channels"
          />
          <p v-else>
            Nomor dan email madrasah belum diisi, jadi pesan belum bisa dikirim.
          </p>
        </CardContent>
      </Card>
    </div>
    <ChoiceArrow
      v-if="visit"
      :choice="`${lastChosen} ${plan}`"
      :from="`.visit-${lastChosen}-choices [aria-pressed='true']`"
      to=".visit-ticket"
    />
  </section>
</template>
