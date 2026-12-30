<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
import {
  formatDate,
  formatWeekday,
  todayWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import RangeField from '@/shared/components/RangeField.vue'
import TextField from '@/shared/components/TextField.vue'
import { questionChannels } from '../utils/questionLinks'
import { visitDays } from '../utils/visitDays'
import ChannelButtons from './ChannelButtons.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ phone: string | null; email: string | null }>()

const TIMES = ['08.00', '09.30', '13.00']
const MOST_PEOPLE = 40
const days = visitDays(todayWib(), 10)

const day = ref(days[0] ?? '')
const time = ref(TIMES[0] ?? '')
const people = ref(2)
const name = ref('')

const plan = computed(
  () =>
    `${formatWeekday(day.value)}, ${formatDate(day.value, 'long')} pukul ${time.value}, ${people.value} orang`,
)
const channels = computed(() =>
  questionChannels(props.phone, props.email, {
    name: name.value,
    topic: 'kunjungan ke madrasah',
    message: `Kami ingin datang ${plan.value}. Apakah waktunya bisa?`,
  }),
)
</script>

<template>
  <section
    id="kunjungan"
    class="visit-section"
    aria-labelledby="visit-heading"
  >
    <LandingSectionHead
      id="visit-heading"
      title="Datang dan lihat sendiri"
      lead="Pilih waktunya, kirim, lalu tunggu kepastian dari madrasah."
    />
    <div class="visit-layout">
      <div class="visit-choices">
        <fieldset class="visit-group">
          <legend>Hari</legend>
          <div class="visit-days">
            <button
              v-for="item in days"
              :key="item"
              type="button"
              class="visit-day"
              :aria-label="`${formatWeekday(item)}, ${formatDate(item, 'long')}`"
              :aria-pressed="item === day"
              @click="day = item"
            >
              <span>{{ formatWeekday(item) }}</span>
              <strong>{{ Number(item.slice(8)) }}</strong>
            </button>
          </div>
        </fieldset>
        <fieldset class="visit-group">
          <legend>Jam</legend>
          <div class="explorer-tabs">
            <Button
              v-for="item in TIMES"
              :key="item"
              class="marker-chip"
              variant="outline"
              type="button"
              :aria-pressed="item === time"
              @click="time = item"
            >
              {{ item }}
            </Button>
          </div>
        </fieldset>
        <RangeField
          v-model="people"
          :label="`Datang berapa orang: ${people}`"
          :min="1"
          :max="MOST_PEOPLE"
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
            Nomor dan email madrasah belum diisi, jadi rencana belum bisa
            dikirim.
          </p>
        </CardContent>
      </Card>
    </div>
  </section>
</template>
