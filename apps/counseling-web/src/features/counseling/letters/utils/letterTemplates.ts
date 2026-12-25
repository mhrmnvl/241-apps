import type { LetterType } from '../types'

const ROMAN_WARNING: Record<number, string> = {
  1: 'I',
  2: 'II',
  3: 'III',
}

export function formatWarningRoman(level: number | null | undefined): string {
  if (!level) return '-'
  return ROMAN_WARNING[level] ?? String(level)
}

export function splitParagraphs(text: string | null | undefined): string[] {
  if (!text) return []
  return text
    .split(/\r?\n+/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0)
}

export interface LetterTemplateDefaults {
  subject: string
  attachmentLabel: string
  bodyText: string
  commitments: string[]
}

const TEMPLATES: Record<LetterType, LetterTemplateDefaults> = {
  PARENT_SUMMONS: {
    subject: 'Panggilan Orang Tua / Wali Siswa',
    attachmentLabel: '-',
    bodyText:
      "Assalamu'alaikum warahmatullahi wabarakatuh.\nDengan hormat, dalam rangka pembinaan dan pendampingan siswa di MTs Persis 241 Al-Ikhlash, kami mengharap kehadiran Bapak/Ibu Orang Tua/Wali siswa pada jadwal berikut:",
    commitments: [],
  },
  WARNING_LETTER: {
    subject: 'Surat Peringatan Pembinaan Siswa',
    attachmentLabel: '-',
    bodyText:
      'Berdasarkan catatan pembinaan dan penegakan tata tertib siswa MTs Persis 241 Al-Ikhlash, bersama surat ini madrasah menyampaikan peringatan resmi kepada siswa bersangkutan sebagai bahan perbaikan dan pembinaan bersama.',
    commitments: [],
  },
  STATEMENT_LETTER: {
    subject: 'Surat Pernyataan Komitmen Siswa',
    attachmentLabel: '-',
    bodyText:
      'Yang bertanda tangan di bawah ini menyatakan kesanggupan untuk mematuhi seluruh tata tertib dan kode etik siswa MTs Persis 241 Al-Ikhlash serta melaksanakan butir komitmen berikut:',
    commitments: [
      'Mematuhi seluruh tata tertib dan kode etik siswa MTs Persis 241 Al-Ikhlash.',
      'Mengikuti arahan serta program pembinaan dari Guru BK dan Wali Kelas.',
    ],
  },
  DISPENSATION: {
    subject: 'Surat Keterangan Dispensasi Kegiatan',
    attachmentLabel: '-',
    bodyText:
      'Yang bertanda tangan di bawah ini menerangkan dan memberikan dispensasi tidak mengikuti kegiatan pembelajaran reguler untuk melaksanakan tugas atau kegiatan resmi madrasah sebagai berikut:',
    commitments: [],
  },
  ATTENDANCE_NOTICE: {
    subject: 'Surat Pemberitahuan Rekapitulasi Kehadiran Siswa',
    attachmentLabel: '-',
    bodyText:
      "Assalamu'alaikum warahmatullahi wabarakatuh.\nDengan hormat, bersama surat ini kami sampaikan laporan rekapitulasi kehadiran siswa sebagai bahan pemantauan dan perhatian bersama antara pihak madrasah dan orang tua/wali.",
    commitments: [],
  },
}

export function getLetterTemplateDefaults(
  type: LetterType,
): LetterTemplateDefaults {
  const tpl = TEMPLATES[type]
  return {
    subject: tpl.subject,
    attachmentLabel: tpl.attachmentLabel,
    bodyText: tpl.bodyText,
    commitments: [...tpl.commitments],
  }
}
