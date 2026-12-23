import { escapeHtml } from '@mts241alikhlash/web-shared/utils/escape-html'
import { dash } from '../dash'
import {
  kopBlock,
  pageFooter,
  renderUnit,
  scoreTable,
  scoreUnits,
  signBlock,
  type PrintedStudentDto,
  type RaporPrintDataDto,
} from './shared'

const CONDUCT_WORDS: Record<string, string> = {
  A: 'Sangat baik',
  B: 'Baik',
  C: 'Cukup',
  D: 'Perlu bimbingan',
}

function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1)
}

function raporPageOne(
  student: PrintedStudentDto,
  data: RaporPrintDataDto,
): string {
  const bodies = scoreUnits(student)
    .map((unit) => `<tbody class="unit">${renderUnit(unit, 'rapor')}</tbody>`)
    .join('')
  return `
    <section class="page nilai p1">
      ${kopBlock(student, data)}
      <h2 class="nilai-title">CAPAIAN HASIL BELAJAR</h2>
      ${scoreTable(bodies, student, true)}
      ${pageFooter(student, 1)}
    </section>`
}

function raporPageTwo(
  student: PrintedStudentDto,
  data: RaporPrintDataDto,
): string {
  const continued = scoreTable('', student, false).replace(
    '<table class="scores rapor">',
    '<table class="scores rapor cont" hidden>',
  )
  const extracurriculars = student.extracurriculars.length
    ? student.extracurriculars
        .map(
          (item, index) =>
            `<tr><td class="center">${index + 1}</td><td>${escapeHtml(item.name)}</td><td class="center">${item.predicate ? escapeHtml(CONDUCT_WORDS[item.predicate] ?? item.predicate) : '-'}</td><td>${item.description ? escapeHtml(item.description) : '-'}</td></tr>`,
        )
        .join('')
    : '<tr><td colspan="4" class="center"><i>Tidak ada data</i></td></tr>'
  const cocurricularList = student.cocurriculars ?? []
  const cocurriculars = cocurricularList.length
    ? cocurricularList
        .map(
          (item, index) =>
            `<tr><td class="center">${index + 1}</td><td>${escapeHtml(item.dimension)}</td><td class="center">${escapeHtml(capitalize(item.predicate))}</td><td>${escapeHtml(`Ananda ${item.predicate} dalam kegiatan: ${item.description}`)}</td></tr>`,
        )
        .join('')
    : student.cocurricularNote
      ? `<tr><td class="center">1</td><td colspan="3">${escapeHtml(student.cocurricularNote)}</td></tr>`
      : '<tr><td colspan="4" class="center"><i>Tidak ada data</i></td></tr>'
  const personality = student.personality
    .map(
      (item, index) =>
        `<tr><td class="center">${index + 1}</td><td>${escapeHtml(item.aspect)}</td><td class="center">${dash(item.letter)}</td><td>${item.letter ? `${escapeHtml(CONDUCT_WORDS[item.letter] ?? item.letter)} dalam ${escapeHtml(item.description)}` : '-'}</td></tr>`,
    )
    .join('')
  const achievementList = student.achievements ?? []
  const achievements = achievementList.length
    ? achievementList
        .map(
          (item, index) =>
            `<tr><td class="center">${index + 1}</td><td>${escapeHtml(item.name)}</td><td class="center">${dash(item.level)}</td><td class="center">${dash(item.rank)}</td><td class="center">${dash(item.field)}</td></tr>`,
        )
        .join('')
    : '<tr><td colspan="5" class="center"><i>Tidak ada data</i></td></tr>'

  return `
    <section class="page nilai p2">
      <div class="blk">${continued}</div>
      <div class="blk"><h3>Kepribadian</h3>
      <table class="scores plain">
        <colgroup><col style="width:6%"><col style="width:38%"><col style="width:10%"><col></colgroup>
        <thead><tr><th class="no-col">No</th><th>Aspek</th><th class="score-col">Predikat</th><th>Keterangan</th></tr></thead>
        <tbody>${personality}</tbody>
      </table></div>
      <div class="blk"><h3>Kokurikuler</h3>
      <table class="scores plain">
        <colgroup><col style="width:6%"><col style="width:30%"><col style="width:18%"><col></colgroup>
        <thead><tr><th class="no-col">No</th><th>Dimensi</th><th class="score-col">Nilai</th><th>Keterangan</th></tr></thead>
        <tbody>${cocurriculars}</tbody>
      </table></div>
      <div class="blk"><h3>Ekstrakurikuler</h3>
      <table class="scores plain">
        <colgroup><col style="width:6%"><col style="width:30%"><col style="width:18%"><col></colgroup>
        <thead><tr><th class="no-col">No</th><th>Kegiatan Ekstrakurikuler</th><th class="score-col">Nilai</th><th>Keterangan</th></tr></thead>
        <tbody>${extracurriculars}</tbody>
      </table></div>
      <div class="blk"><h3>Prestasi</h3>
      <table class="scores plain">
        <colgroup><col style="width:6%"><col style="width:30%"><col style="width:24%"><col style="width:14%"><col></colgroup>
        <thead><tr><th class="no-col">No</th><th>Jenis Prestasi</th><th>Tingkat</th><th>Juara</th><th>Bidang</th></tr></thead>
        <tbody>${achievements}</tbody>
      </table></div>
      <div class="blk"><h3>Ketidakhadiran</h3>
      <table class="scores plain">
        <colgroup><col><col><col></colgroup>
        <thead><tr><th>Sakit</th><th>Izin</th><th>Alpa</th></tr></thead>
        <tbody><tr><td class="center">${student.absence.sickDays} Hari</td><td class="center">${student.absence.excusedDays} Hari</td><td class="center">${student.absence.absentDays} Hari</td></tr></tbody>
      </table></div>
      <div class="blk"><h3>Catatan Wali Kelas</h3>
      <div class="note">${dash(student.homeroomNote)}</div></div>
      <div class="blk"><h3>Tanggapan Orang Tua/Wali</h3>
      <div class="note">&nbsp;<br><br></div></div>
      ${student.promotion ? `<div class="blk"><p class="promotion">Keterangan Kenaikan Kelas: ${escapeHtml(student.promotion)}</p></div>` : ''}
      <div class="blk">${signBlock(data)}</div>
      ${pageFooter(student, 2)}
    </section>`
}

export function detailPage(
  student: PrintedStudentDto,
  data: RaporPrintDataDto,
): string {
  return raporPageOne(student, data) + raporPageTwo(student, data)
}
