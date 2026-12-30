<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { SCHOOL_COMPARISON } from '../data/schoolGuides'
import { entryAcademicYear } from '../utils/entryYear'
import LandingSectionHead from './LandingSectionHead.vue'

const GRADES = [1, 2, 3, 4, 5, 6]
const grade = ref(6)
const entryYear = computed(() => entryAcademicYear(grade.value, todayWib()))
</script>

<template>
  <section
    id="kenal-mts"
    class="madrasah-section"
    aria-labelledby="madrasah-heading"
  >
    <LandingSectionHead
      id="madrasah-heading"
      title="Apa bedanya MTs dengan SMP?"
      lead="Keduanya setara. MTs menambah pelajaran agama dan Bahasa Arab."
    />
    <div class="comparison-frame">
      <Table class="comparison">
        <TableHeader>
          <TableRow>
            <TableHead scope="col">Yang dibandingkan</TableHead>
            <TableHead scope="col">MTs</TableHead>
            <TableHead scope="col">SMP</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow
            v-for="row in SCHOOL_COMPARISON"
            :key="row.topic"
          >
            <TableCell
              role="rowheader"
              class="font-semibold"
              >{{ row.topic }}</TableCell
            >
            <TableCell data-school="MTs">{{ row.islamic }}</TableCell>
            <TableCell data-school="SMP">{{ row.general }}</TableCell>
          </TableRow>
        </TableBody>
      </Table>
    </div>
    <div class="entry">
      <div>
        <h3 class="entry-title">Sekarang anakmu kelas berapa?</h3>
        <div
          class="grade-choices marker-tabs marker-tabs--gold"
          role="group"
          aria-label="Kelas anak sekarang"
        >
          <Button
            v-for="item in GRADES"
            :key="item"
            type="button"
            variant="ghost"
            class="marker-tab"
            :aria-label="`Kelas ${item} SD atau MI`"
            :aria-pressed="item === grade"
            @click="grade = item"
          >
            {{ item }}
          </Button>
        </div>
      </div>
      <p
        class="entry-result"
        role="status"
      >
        Masuk MTs tahun ajaran
        <strong>{{ entryYear }}</strong>
      </p>
    </div>
  </section>
</template>
