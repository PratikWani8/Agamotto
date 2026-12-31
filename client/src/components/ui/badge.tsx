import * as React from 'react';
import { cva, type VariantProps } from 'class-variance-authority';
import { cn } from '@/lib/utils';

const badgeStyles = cva(
  'inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold tracking-tight transition-colors whitespace-nowrap',
  {
    variants: {
      variant: {
        default: 'border-transparent bg-primary/12 text-primary',
        secondary: 'border-border bg-secondary text-secondary-foreground',
        outline: 'border-border text-muted-foreground bg-transparent',
        success: 'border-[#229B70]/25 bg-[#229B70]/10 text-[#197856] dark:text-[#4ED2A3]',
        warning: 'border-[#D99A38]/30 bg-[#D99A38]/12 text-[#9E6B15] dark:text-[#F0BA63]',
        danger: 'border-[#D9535D]/25 bg-[#D9535D]/10 text-[#B4333D] dark:text-[#F17E87]',
        lavender: 'border-[#655FA6]/25 bg-[#655FA6]/10 text-[#524C91] dark:text-[#B4AEE8]',
        mauve: 'border-[#B1676A]/25 bg-[#B1676A]/10 text-[#8F4D50] dark:text-[#DF9FA2]',
      },
    },
    defaultVariants: {
      variant: 'default',
    },
  }
);

export interface BadgeProps
  extends React.HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeStyles> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return <span className={cn(badgeStyles({ variant }), className)} {...props} />;
}
