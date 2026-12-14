import { RAPOR_BASE_CSS } from './baseCss'
import { identitasPage } from './identitas'
import { nilaiPage } from './nilai'
import { detailPage } from './rapor'
import { rekapPage } from './rekap'
import { sampulPage } from './sampul'
import { RAPOR_SAMPUL_BIO_CSS } from './sampulBioCss'
import type {
  PrintedStudentDto,
  RaporPrintDataDto,
  RaporPrintPart,
} from './shared'

function studentPage(
  student: PrintedStudentDto,
  data: RaporPrintDataDto,
  part: RaporPrintPart,
): string {
  if (part === 'sampul') return sampulPage(student, data)
  if (part === 'identitas') return identitasPage(student, data)
  if (part === 'nilai') return nilaiPage(student, data)
  if (part === 'rekap') return rekapPage(student, data)
  return detailPage(student, data)
}

export function buildRaporHtml(
  data: RaporPrintDataDto,
  part: RaporPrintPart = 'rapor',
): string {
  const pages = data.students
    .map((student) => studentPage(student, data, part))
    .join('')
  return `<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="utf-8">
  <title>Laporan Hasil Pendidikan Santri</title>
  <style>${RAPOR_BASE_CSS}${RAPOR_SAMPUL_BIO_CSS}</style>
</head>
<body>${pages}</body>
</html>`
}

export { paginateRaporDocument } from './paginateRapor'
