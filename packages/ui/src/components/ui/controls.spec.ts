// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { Badge, badgeVariants, type BadgeVariants } from './badge'
import { Button, buttonVariants } from './button'
import { Checkbox } from './checkbox'
import { Input } from './input'
import { Label } from './label'
import { NativeSelect } from './native-select'
import { Select, SelectTrigger } from './select'
import { FloatingLabelField, LABEL_ABOVE_KEY } from './form'
import { Slider } from './slider'
import { Switch } from './switch'
import { Textarea } from './textarea'

const md = 'h-[var(--control-h-md,2rem)]'

describe('button', () => {
  it('default size reads the md control height, text and icon tokens', () => {
    const c = buttonVariants()
    expect(c).toContain(md)
    expect(c).toContain('text-control')
    expect(c).toContain(
      '[&_svg:not([class*=size-])]:size-[var(--icon-control,0.875rem)]',
    )
  })

  it('sizes map to the control tokens', () => {
    expect(buttonVariants({ size: 'sm' })).toContain(
      'h-[var(--control-h-sm,1.5rem)]',
    )
    expect(buttonVariants({ size: 'lg' })).toContain(
      'h-[var(--control-h-lg,2.25rem)]',
    )
    expect(buttonVariants({ size: 'xs' })).toContain(
      'h-[var(--control-h-xs,1.25rem)]',
    )
    expect(buttonVariants({ size: 'icon' })).toContain(
      'size-[var(--control-h-md,2rem)]',
    )
  })

  it('keeps the variant and size names', () => {
    for (const variant of [
      'default',
      'outline',
      'secondary',
      'ghost',
      'destructive',
      'link',
    ] as const) {
      expect(buttonVariants({ variant })).toBeTruthy()
    }
    for (const size of [
      'default',
      'xs',
      'sm',
      'lg',
      'icon',
      'icon-xs',
      'icon-sm',
      'icon-lg',
    ] as const) {
      expect(buttonVariants({ size })).toBeTruthy()
    }
  })

  it('marks focus with a background tint instead of a ring', () => {
    for (const variant of [
      'default',
      'outline',
      'secondary',
      'ghost',
      'destructive',
    ] as const) {
      const c = buttonVariants({ variant })
      expect(c).toContain('focus-visible:ring-0')
      expect(c).toMatch(/focus-visible:bg-/)
      expect(c).not.toContain('focus-visible:ring-2')
    }
  })

  it('the second button is a thin tint of the main colour', () => {
    const c = buttonVariants({ variant: 'outline' })
    expect(c).toContain('bg-secondary')
    expect(c).toContain('text-secondary-foreground')
    expect(c).not.toContain('bg-background')
  })

  it('a red second button is tinted red', () => {
    const c = buttonVariants({ variant: 'outline-destructive' })
    expect(c).toContain('text-destructive')
    expect(c).toContain('bg-destructive-soft')
  })

  it('a button that opens a choice looks like a field', () => {
    const c = buttonVariants({ variant: 'field' })
    expect(c).toContain('border-input')
    expect(c).toContain('bg-transparent')
    expect(c).toContain('font-normal')
  })

  it('a per-page height still wins', () => {
    const w = mount(Button, { props: { class: 'h-10' } })
    expect(w.classes()).toContain('h-10')
    expect(w.classes()).not.toContain(md)
  })
})

describe('badge', () => {
  it.each([
    'default',
    'secondary',
    'outline',
    'success',
    'warning',
    'info',
    'destructive',
  ] as const)('%s is a pill with a thin background', (variant) => {
    const c = badgeVariants({ variant })
    expect(c).toContain('text-control')
    expect(c).toContain('rounded-full')
    expect(c).toMatch(/\bbg-/)
  })

  it('a status has an icon, a plain tag has none', () => {
    const icons = (variant: BadgeVariants['variant']) =>
      mount(Badge, { props: { variant }, slots: { default: 'Teks' } }).findAll(
        'svg[aria-hidden="true"]',
      ).length
    for (const status of ['success', 'warning', 'info', 'destructive'] as const)
      expect(icons(status), status).toBe(1)
    for (const tag of ['default', 'secondary', 'outline'] as const)
      expect(icons(tag), tag).toBe(0)
  })

  it('an icon of the page takes the place of the standard one', () => {
    const badge = mount(Badge, {
      props: { variant: 'success' },
      slots: { default: '<svg id="own" /> Terkunci' },
    })
    expect(badge.get('svg:not(#own)').classes()).toContain('has-[~svg]:hidden')
  })
})

describe('form controls', () => {
  it('input is md height and transparent, focus only changes the border', () => {
    const c = mount(Input).classes()
    expect(c).toContain(md)
    expect(c).toContain('bg-transparent')
    expect(c).not.toContain('bg-input/20')
    expect(c).toContain('focus-visible:border-ring')
    expect(c).not.toContain('focus-visible:ring-2')
    expect(c).not.toContain('aria-invalid:ring-2')
  })

  it('textarea is transparent, focus only changes the border', () => {
    const c = mount(Textarea).classes()
    expect(c).toContain('bg-transparent')
    expect(c).not.toContain('bg-input/20')
    expect(c).toContain('focus-visible:border-ring')
    expect(c).not.toContain('focus-visible:ring-2')
    expect(c).not.toContain('aria-invalid:ring-2')
  })

  it('select trigger reads the md and sm control heights', () => {
    const c = mount(Select, { slots: { default: SelectTrigger } })
      .get('[data-slot=select-trigger]')
      .classes()
      .join(' ')
    expect(c).toContain('data-[size=default]:h-[var(--control-h-md,2rem)]')
    expect(c).toContain('data-[size=sm]:h-[var(--control-h-sm,1.5rem)]')
    expect(c).toContain('focus-visible:border-ring')
    expect(c).not.toContain('focus-visible:ring-2')
  })

  it('native select reads the md control height', () => {
    const w = mount(NativeSelect)
    expect(w.find('select').classes()).toContain(md)
    expect(w.find('select').classes()).not.toContain('focus-visible:ring-2')
  })

  it('label uses the control text token', () => {
    const c = mount(Label).classes()
    expect(c).toContain('text-control')
  })

  it('checkbox and switch keep their slots and use the reka state attributes', () => {
    const checkbox = mount(Checkbox)
    const box = checkbox.get('[data-slot=checkbox]')
    expect(box.classes().join(' ')).toContain('data-[state=checked]:bg-primary')
    expect(box.classes().join(' ')).toContain(
      'data-[state=indeterminate]:bg-primary',
    )
    const sw = mount(Switch)
    const toggle = sw.get('[data-slot=switch]')
    expect(toggle.classes().join(' ')).toContain(
      'data-[state=checked]:bg-primary',
    )
  })
})

describe('slider', () => {
  it('names the handle that assistive technology reads', () => {
    const handle = mount(Slider, {
      props: {
        modelValue: [20],
        label: 'Travel time',
        valueText: '20 minutes',
      },
    }).get('[role="slider"]')
    expect(handle.attributes('aria-label')).toBe('Travel time')
    expect(handle.attributes('aria-valuetext')).toBe('20 minutes')
  })
})

describe('field label', () => {
  const field = (provide: Record<symbol, boolean>) =>
    mount(FloatingLabelField, {
      props: { label: 'Name', for: 'name', error: 'Write a name' },
      slots: { default: '<input id="name">' },
      global: { provide },
    })

  it('floats unless the page asks for labels above', () => {
    expect(field({}).classes()).toContain('ff')
  })

  it('stands above its field with the error below', () => {
    const wrapper = field({ [LABEL_ABOVE_KEY]: true })
    expect(wrapper.classes()).not.toContain('ff')
    expect([...wrapper.element.children].map(({ tagName }) => tagName)).toEqual(
      ['LABEL', 'INPUT', 'P'],
    )
    expect(wrapper.get('label').attributes('for')).toBe('name')
    expect(wrapper.get('label').text()).toBe('Name')
    expect(wrapper.get('[role="alert"]').attributes('id')).toBe('name-error')
  })
})
