import { REPORT_CARD_BASE_CSS } from './baseCss'
import { identityPage } from './identity'
import { scoresPage } from './scores'
import { detailPage } from './report'
import { recapPage } from './recap'
import { coverPage } from './cover'
import { COVER_BIO_CSS } from './coverBioCss'
import type {
  PrintedStudentDto,
  ReportCardPrintDataDto,
  ReportCardPrintPart,
} from './shared'

function studentPage(
  student: PrintedStudentDto,
  data: ReportCardPrintDataDto,
  part: ReportCardPrintPart,
): string {
  if (part === 'cover') return coverPage(student, data)
  if (part === 'identity') return identityPage(student, data)
  if (part === 'scores') return scoresPage(student, data)
  if (part === 'recap') return recapPage(student, data)
  return detailPage(student, data)
}

export function buildReportCardHtml(
  data: ReportCardPrintDataDto,
  part: ReportCardPrintPart = 'report',
): string {
  const pages = data.students
    .map((student) => studentPage(student, data, part))
    .join('')
  return `<!DOCTYPE html>
<html lang="id">
<head>
  <meta charset="utf-8">
  <title>Laporan Hasil Pendidikan Siswa</title>
  <style>${REPORT_CARD_BASE_CSS}${COVER_BIO_CSS}</style>
</head>
<body>${pages}</body>
</html>`
}

export { paginateReportCardDocument } from './paginateReportCard'
