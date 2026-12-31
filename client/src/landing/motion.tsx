import { type ReactNode } from 'react';
import { motion } from 'framer-motion';

export const EASE_EDITORIAL = [0.22, 1, 0.36, 1] as const;

export function Reveal({
  children,
  className = '',
  delay = 0,
  y = 22,
}: {
  children: ReactNode;
  className?: string;
  delay?: number;
  y?: number;
}) {
  return (
    <motion.div
      initial={{ opacity: 0, y }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, amount: 0.18 }}
      transition={{ duration: 0.72, delay, ease: EASE_EDITORIAL }}
      className={className}
    >
      {children}
    </motion.div>
  );
}

export function Eyebrow({
  index,
  label,
  className = '',
}: {
  index?: string;
  label: string;
  className?: string;
}) {
  return (
    <div
      className={`inline-flex items-center gap-3 font-mono text-[11px] uppercase tracking-[0.2em] text-[#A5A1B1] ${className}`}
    >
      {index && (
        <span className="text-[#8B78FF] tabular-nums">{index}</span>
      )}
      <span className="h-px w-6 bg-[#292633]" aria-hidden="true" />
      <span>{label}</span>
    </div>
  );
}
