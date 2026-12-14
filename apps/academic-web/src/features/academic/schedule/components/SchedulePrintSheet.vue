<script setup lang="ts">
import { nextTick } from 'vue'
import { FREE_PERIOD } from '../logic/scheduleSheet'
import type { ScheduleSheet } from '../logic/scheduleSheet'

const props = defineProps<{ sheet: ScheduleSheet }>()

async function print() {
  await nextTick()
  window.print()
}

defineExpose({ print })
</script>

<template>
  <Teleport to="body">
    <div class="schedule-print">
      <header class="schedule-print-head">
        <h1>{{ props.sheet.title }}</h1>
        <p>{{ props.sheet.subtitle }}</p>
      </header>
      <table class="schedule-print-grid">
        <thead>
          <tr>
            <th class="col-period">Jam</th>
            <th class="col-time">Waktu</th>
            <th
              v-for="label in props.sheet.dayLabels"
              :key="label"
            >
              {{ label }}
            </th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(row, r) in props.sheet.rows"
            :key="r"
            :class="{ 'is-interruption': row.isInterruption }"
          >
            <td class="col-period">{{ row.period }}</td>
            <td class="col-time">{{ row.time }}</td>
            <td
              v-if="row.spansAllDays"
              :colspan="props.sheet.dayLabels.length"
            >
              {{ row.cells[0]?.title }}
            </td>
            <td
              v-for="(cell, c) in row.cells"
              v-else
              :key="c"
              :class="{ 'is-taken': cell.isInterruption }"
            >
              <span
                class="cell-title"
                :class="{ 'is-free': cell.title === FREE_PERIOD }"
              >
                {{ cell.title }}
              </span>
              <span
                v-if="cell.subtitle"
                class="cell-subtitle"
              >
                {{ cell.subtitle }}
              </span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </Teleport>
</template>

<style>
.schedule-print {
  display: none;
}

@media print {
  @page {
    size: A4 landscape;
    margin: 10mm;
  }
  body > *:not(.schedule-print) {
    display: none !important;
  }
  .schedule-print {
    display: block !important;
    font-family: ui-sans-serif, system-ui, sans-serif;
    color: #0f172a;
    -webkit-print-color-adjust: exact;
    print-color-adjust: exact;
  }
  .schedule-print-head {
    text-align: center;
    margin-bottom: 6mm;
  }
  .schedule-print-head h1 {
    font-size: 14pt;
    font-weight: 700;
    margin: 0;
  }
  .schedule-print-head p {
    font-size: 9pt;
    color: #475569;
    margin: 1mm 0 0;
  }
  .schedule-print-grid {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
    font-size: 8pt;
  }
  .schedule-print-grid th,
  .schedule-print-grid td {
    border: 0.3mm solid #94a3b8;
    padding: 2mm 1.5mm;
    text-align: center;
    vertical-align: middle;
  }
  .schedule-print-grid th {
    background: #f1f5f9;
    font-weight: 600;
  }
  .schedule-print-grid thead {
    display: table-header-group;
  }
  .schedule-print-grid tr {
    break-inside: avoid;
    page-break-inside: avoid;
  }
  .col-period {
    width: 18mm;
    font-weight: 600;
  }
  .col-time {
    width: 22mm;
    color: #475569;
    white-space: nowrap;
  }
  .is-interruption td {
    background: #fef3c7;
    color: #92400e;
    font-weight: 600;
  }
  .schedule-print-grid td.is-taken {
    background: #fef3c7;
    color: #92400e;
    font-style: italic;
  }
  .cell-title {
    display: block;
    font-weight: 600;
  }
  .cell-title.is-free {
    font-weight: 400;
    color: #cbd5e1;
  }
  .cell-subtitle {
    display: block;
    margin-top: 0.5mm;
    font-size: 7pt;
    color: #475569;
  }
}
</style>
