// @vitest-environment happy-dom
import { enableAutoUnmount, mount, RouterLinkStub } from '@vue/test-utils'
import { afterEach, expect, it } from 'vitest'
import LandingHeroSection from './LandingHeroSection.vue'
import LandingCtaSection from './LandingCtaSection.vue'

const LABEL = 'Daftar siswa baru tahun ajaran mendatang melalui portal PPDB'

enableAutoUnmount(afterEach)

it.each(['hero', 'closing'])(
  'allows the long registration label to wrap in the %s',
  (section) => {
    const style = document.createElement('style')
    style.textContent =
      '.whitespace-nowrap { white-space: nowrap; } .whitespace-normal { white-space: normal; }'
    const page = document.createElement('div')
    page.className = 'landing-page-shell'
    page.style.width = '320px'
    document.head.append(style)
    document.body.append(page)
    const global = { stubs: { RouterLink: RouterLinkStub } }
    try {
      const hero = mount(LandingHeroSection, {
        attachTo: page,
        global,
        props: {
          hero: {
            headline: 'Al-Ikhlash',
            description: 'Madrasah',
            primaryCtaLabel: LABEL,
            primaryCtaUrl: '/admission',
            slides: [],
          },
          hasCurriculum: true,
        },
      })
      const closing = mount(LandingCtaSection, {
        attachTo: page,
        global,
        props: { ctaLabel: LABEL, ctaUrl: '/admission' },
      })
      const wrapper = section === 'hero' ? hero : closing
      const signup = wrapper.get('a[href="/admission"]')
      expect(signup.text()).toBe(LABEL)
      expect(getComputedStyle(signup.element).whiteSpace).toBe('normal')
      const other = wrapper.get('[data-variant="outline"]')
      expect(getComputedStyle(other.element).whiteSpace).toBe('nowrap')
    } finally {
      page.remove()
      style.remove()
    }
  },
)
