import { h, type Component } from 'vue'
import { Button, type ButtonVariants } from '@mts241alikhlash/ui/button'

export function rowActionButton(options: {
  testId: string
  label: string
  icon: Component
  onClick: () => void
  variant?: ButtonVariants['variant']
  disabled?: boolean
}) {
  return h(
    Button,
    {
      type: 'button',
      size: 'sm',
      variant: options.variant ?? 'outline',
      disabled: options.disabled,
      'data-testid': options.testId,
      onClick: options.onClick,
    },
    () => [h(options.icon, { 'aria-hidden': 'true' }), options.label],
  )
}
