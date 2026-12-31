import type { RouterScrollBehavior } from 'vue-router'

function isReducedMotion(): boolean {
  if (
    typeof window === 'undefined' ||
    typeof window.matchMedia !== 'function'
  ) {
    return false
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

function queryHashElement(selector: string): Element | null | 'invalid' {
  try {
    return document.querySelector(selector)
  } catch {
    return 'invalid'
  }
}

function waitForHashElement(
  selector: string,
  maxAttempts = 30,
): Promise<boolean> {
  if (typeof document === 'undefined') return Promise.resolve(false)
  const initial = queryHashElement(selector)
  if (initial === 'invalid') return Promise.resolve(false)
  if (initial) return Promise.resolve(true)

  return new Promise((resolve) => {
    let attempt = 0
    const check = () => {
      const match = queryHashElement(selector)
      if (match === 'invalid') {
        resolve(false)
        return
      }
      if (match) {
        resolve(true)
        return
      }
      attempt += 1
      if (attempt >= maxAttempts) {
        resolve(false)
        return
      }
      setTimeout(check, 50)
    }
    setTimeout(check, 50)
  })
}

export const portalScrollBehavior: RouterScrollBehavior = async (
  to,
  from,
  savedPosition,
) => {
  if (savedPosition) {
    return savedPosition
  }

  if (to.hash) {
    const behavior = isReducedMotion() ? 'auto' : 'smooth'
    const found = await waitForHashElement(to.hash)
    if (found) {
      const element = queryHashElement(to.hash)
      const margin =
        element && element !== 'invalid'
          ? Number.parseFloat(getComputedStyle(element).scrollMarginTop)
          : 0
      return { el: to.hash, behavior, top: margin || 80 }
    }
  }

  if (to.meta.keepsPosition && to.path === from.path) return false
  return { top: 0 }
}
