import { describe, expect, it } from 'vitest'
import type { components } from '@mts241alikhlash/assessment-api'
import { buildLeggerHtml } from './leggerTemplate'

type LeggerDto = components['schemas']['LeggerDto']

describe('buildLeggerHtml', () => {
  it('renders A4 landscape HTML and splits >16 subjects into balanced parts with summary only on final block', () => {
    const subjects = Array.from({ length: 18 }, (_, i) => ({
      subjectId: `sub-${i + 1}`,
      name: i === 0 ? 'Mapel <1>' : `Mapel ${i + 1}`,
      code: `M${i + 1}`,
      group: null,
    }))
    const dto: LeggerDto = {
      classroomId: 'c1',
      semesterId: 's1',
      className: 'VIII-B',
      semesterName: 'Genap',
      academicYearName: '2026/2027',
      school: { name: 'MTs Persis 241', addressLines: ['Bandung'] },
      subjects,
      students: [
        {
          enrollmentId: 'e1',
          studentName: 'Aisyah',
          studentNis: '1001',
          scores: { 'sub-1': 90 },
          total: 1350.5,
          average: 84.4,
          rank: 1,
          absence: { sickDays: 1, excusedDays: 2, absentDays: 0 },
        },
      ],
    }

    const html = buildLeggerHtml(dto)
    expect(html).toContain('@page { size: A4 landscape; margin: 8mm; }')
    expect(html).toContain('TeXGyrePagella-Regular')
    expect(html).toContain('TeXGyrePagella-Bold')
    expect(html).toContain("font-family: 'TeX Gyre Pagella'")
    expect(html).toContain('src="/kop-surat.jpg"')
    expect(html).toContain('1 dari 2')
    expect(html).toContain('2 dari 2')
    expect(html).toContain('Mapel &lt;1&gt;')
    const sections = html.split('<section class="block">').slice(1)
    expect(sections).toHaveLength(2)
    expect(sections[0]).not.toContain('<span>Jumlah</span>')
    expect(sections[1]).toContain('<span>Jumlah</span>')
    expect(sections[1]).toContain('>1.350,5<')
    expect(sections[1]).toContain('>84,4<')
  })
})
