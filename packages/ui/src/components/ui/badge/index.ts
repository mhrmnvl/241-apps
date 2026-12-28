import type { VariantProps } from 'class-variance-authority'
import { cva } from 'class-variance-authority'

export { default as Badge } from './Badge.vue'

export const badgeVariants = cva(
  'gap-1 rounded-full px-2 py-1 text-control font-medium leading-none whitespace-nowrap inline-flex w-fit shrink-0 items-center justify-center [&>svg]:pointer-events-none [&>svg]:size-3 [&>svg]:shrink-0',
  {
    variants: {
      variant: {
        default: 'bg-primary/12 text-primary',
        secondary: 'bg-foreground/8 text-muted-foreground',
        outline: 'bg-secondary text-foreground',
        ghost: 'text-muted-foreground',
        success: 'bg-success-soft text-success',
        warning: 'bg-warning-soft text-warning',
        info: 'bg-info-soft text-info',
        destructive: 'bg-destructive-soft text-destructive',
        link: 'text-primary underline-offset-4 hover:underline',
      },
    },
    defaultVariants: {
      variant: 'outline',
    },
  },
)
export type BadgeVariants = VariantProps<typeof badgeVariants>
export type BadgeVariant = NonNullable<BadgeVariants['variant']>
