import { ref } from 'vue'
import { describe, expect, it } from 'vitest'
import { useMenuVisibility } from '@mts241alikhlash/web-shared/composables/useMenuVisibility'
import { menuSections } from '@/config/menuConfig'

function visibleUrls(permissions: string[]): string[] {
  const { filteredSections } = useMenuVisibility(menuSections, {
    roles: ref([]),
    permissions: ref(permissions),
  })
  return filteredSections.value.flatMap((section) =>
    section.items.flatMap((item) =>
      item.items ? item.items.map((sub) => sub.url) : [item.url],
    ),
  )
}

describe('employee-web menuConfig', () => {
  it('shows self-service presence and payslip items without admin credentials permission', () => {
    const urls = visibleUrls([
      'presence-records.read-own',
      'leave-requests.read-own',
      'payroll-payslips.read-own',
    ])
    expect(urls).toContain('/dashboard')
    expect(urls).toContain('/attendance/my-attendance')
    expect(urls).toContain('/attendance/my-leave')
    expect(urls).toContain('/salary/my-payslip')
    expect(urls).not.toContain('/attendance/cards')
    expect(urls).not.toContain('/salary/runs')
  })

  it('gates contract-types on employment-types.read and hides empty sections', () => {
    expect(visibleUrls(['employees.read'])).toContain('/staff')
    expect(visibleUrls(['employees.read'])).toContain('/staff/accounts')
    expect(visibleUrls(['employees.read'])).not.toContain('/contract-types')
    expect(visibleUrls(['employment-types.read'])).toContain('/contract-types')
    expect(visibleUrls(['positions.read'])).toContain('/job-positions')
    expect(visibleUrls(['positions.read'])).toContain('/job-categories')
  })

  it('uses direct Indonesian labels instead of i18n keys', () => {
    const labels = menuSections.map((s) => s.label)
    expect(labels).toEqual(['Utama', 'Kepegawaian', 'Presensi', 'Penggajian'])
  })
})
