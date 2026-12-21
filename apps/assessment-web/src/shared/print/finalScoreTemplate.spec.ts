import { describe, expect, it } from 'vitest'
import type { components } from '@mts241alikhlash/assessment-api'
import { buildFinalScoreHtml } from './finalScoreTemplate'

type SubjectFinalScorePrintDto =
  components['schemas']['SubjectFinalScorePrintDto']

describe('buildFinalScoreHtml', () => {
  it('renders A4 portrait HTML with kop-surat, sorted students, dynamic columns, manual footnote, and escaping', () => {
    const dto: SubjectFinalScorePrintDto = {
      classroomId: 'c1',
      semesterId: 's1',
      className: 'VII-A',
      semesterName: 'Ganjil',
      academicYearName: '2026/2027',
      isLocked: false,
      school: { name: 'MTs Persis 241', addressLines: ['Bandung'] },
      subject: {
        subjectId: 'sub1',
        name: 'Matematika <script>alert(1)</script>',
        code: 'MTK',
        passingScore: 75,
        canEditManual: true,
        hasUnsentChanges: false,
        students: [
          {
            enrollmentId: 'e2',
            studentName: 'Zaki',
            studentNis: '002',
            studentNisn: '999',
            sumatif: 80,
            sas: null,
            score: 82,
            manualScore: 82,
            calculatedScore: 80,
            predicate: 'B',
            isComplete: true,
            weights: { sumatif: 60, sas: 40 },
            items: [],
          },
          {
            enrollmentId: 'e1',
            studentName: 'Ahmad',
            studentNis: '001',
            studentNisn: '888',
            sumatif: 70,
            sas: null,
            score: 70,
            manualScore: null,
            calculatedScore: 70,
            predicate: 'C',
            isComplete: false,
            weights: { sumatif: 60, sas: 40 },
            items: [],
          },
        ],
      },
    }

    const html = buildFinalScoreHtml(dto)
    expect(html).toContain('@page { size: A4 portrait; margin: 12mm 10mm; }')
    expect(html).toContain("url('/fonts/TeXGyrePagella-Regular.woff2')")
    expect(html).toContain("url('/fonts/TeXGyrePagella-Bold.woff2')")
    expect(html).toContain("font-family: 'TeX Gyre Pagella'")
    expect(html).toContain('src="/kop-surat.jpg"')
    expect(html).toContain('Rerata Sumatif')
    expect(html).not.toContain('<th>ASAS</th>')
    expect(html).toContain('82*')
    expect(html).toContain('* Nilai akhir diubah.')
    expect(html).not.toContain('<script>alert(1)</script>')
    expect(html.indexOf('Ahmad')).toBeLessThan(html.indexOf('Zaki'))
  })
})
