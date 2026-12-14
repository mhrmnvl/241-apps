// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import type { AttendanceTrendPoint } from '../types'
import AttendanceTrendChart from './AttendanceTrendChart.vue'

function makePoint(
  month: number,
  monthLabel: string,
  percentage: number,
): AttendanceTrendPoint {
  return {
    year: 2026,
    month,
    monthLabel,
    PRESENT: percentage,
    LATE: 0,
    SICK: 0,
    EXCUSED: 0,
    ABSENT: 100 - percentage,
    total: 100,
    percentage,
  }
}

describe('AttendanceTrendChart', () => {
  it('shows Indonesian empty message when trendData has 0 points', () => {
    const wrapper = mount(AttendanceTrendChart, {
      props: { trendData: [] },
    })

    expect(wrapper.find('svg').exists()).toBe(false)
    expect(wrapper.text()).toContain(
      'Belum ada data kehadiran pada semester ini untuk ditampilkan.',
    )
  })

  it('renders a single point centered without NaN coordinates', () => {
    const wrapper = mount(AttendanceTrendChart, {
      props: { trendData: [makePoint(8, 'Agustus', 92.5)] },
    })

    const svg = wrapper.find('svg[role="img"]')
    expect(svg.exists()).toBe(true)
    expect(svg.attributes('aria-label')).toContain('Tren')
    const circle = wrapper.find('circle')
    expect(circle.exists()).toBe(true)
    expect(circle.attributes('cx')).not.toContain('NaN')
    expect(circle.attributes('cy')).not.toContain('NaN')
    expect(wrapper.html()).not.toContain('NaN')
  })

  it('renders SVG path for multiple points and displays hover tooltip details', async () => {
    const wrapper = mount(AttendanceTrendChart, {
      props: {
        trendData: [
          makePoint(8, 'Agustus', 85),
          makePoint(9, 'September', 94.5),
          makePoint(10, 'Oktober', 91),
        ],
      },
    })

    const svg = wrapper.find('svg[role="img"]')
    expect(svg.exists()).toBe(true)
    expect(wrapper.find('path[data-testid="trend-line"]').exists()).toBe(true)
    expect(wrapper.find('path[data-testid="trend-area"]').exists()).toBe(true)

    const points = wrapper.findAll('circle[data-testid="trend-point"]')
    expect(points).toHaveLength(3)
    await points[1].trigger('mouseenter')

    expect(wrapper.text()).toContain('September')
    expect(wrapper.text()).toContain('94.5%')
  })
})
