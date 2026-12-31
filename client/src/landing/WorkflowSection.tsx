import { motion } from 'framer-motion';
import { EASE_EDITORIAL, Eyebrow, Reveal } from './motion';

const STAGES = [
  {
    num: '01',
    title: 'Intercept',
    caption: 'Capture supported agent actions through platform-specific integrations and hooks.',
    meta: 'PreToolUse / hook bridge',
    accent: '#8B78FF',
  },
  {
    num: '02',
    title: 'Trace',
    caption: 'Identify source provenance and propagate taint through files and agent sessions.',
    meta: 'Source → session → file',
    accent: '#E8B45D',
  },
  {
    num: '03',
    title: 'Evaluate',
    caption: 'Apply deterministic security policies using taint status and blast radius.',
    meta: 'TAINT × BLAST RADIUS',
    accent: '#B9A9FF',
  },
  {
    num: '04',
    title: 'Decide',
    caption: 'Return ACT, ASK, or REFUSE before the protected action proceeds.',
    meta: 'ACT · ASK · REFUSE',
    accent: '#48C99A',
  },
];

export function WorkflowSection() {
  return (
    <section id="how-it-works" className="relative py-24 sm:py-32">
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <Reveal>
          <Eyebrow index="04" label="How It Works" />
          <h2 className="mt-6 max-w-[820px] text-[clamp(2rem,4.1vw,3.6rem)] font-bold leading-[1.06] tracking-[-0.03em] text-[#F4F1F8]">
            A security checkpoint between{' '}
            <span className="font-serif-display font-normal italic text-[#B9A9FF]">
              intent and execution.
            </span>
          </h2>
        </Reveal>

        {/* Horizontal desktop / vertical mobile pipeline */}
        <div className="relative mt-16">
          {/* Connecting desktop horizontal line */}
          <div
            aria-hidden="true"
            className="pointer-events-none absolute left-0 right-0 top-[26px] hidden h-px bg-[#292633] lg:block"
          />
          <motion.div
            aria-hidden="true"
            initial={{ scaleX: 0 }}
            whileInView={{ scaleX: 1 }}
            viewport={{ once: true, amount: 0.3 }}
            transition={{ duration: 1.1, ease: EASE_EDITORIAL }}
            className="pointer-events-none absolute left-0 right-0 top-[26px] hidden h-[1.5px] origin-left bg-gradient-to-r from-[#8B78FF] via-[#E8B45D] to-[#48C99A] lg:block"
          />

          <div className="grid gap-10 lg:grid-cols-4 lg:gap-8">
            {STAGES.map((stage, idx) => (
              <Reveal key={stage.num} delay={idx * 0.1} className="relative pl-12 lg:pl-0">
                {/* Mobile vertical connector */}
                {idx < STAGES.length - 1 && (
                  <div
                    aria-hidden="true"
                    className="absolute bottom-[-2.5rem] left-[17px] top-12 w-px bg-[#292633] lg:hidden"
                  />
                )}

                <div
                  className="absolute left-0 top-0 flex h-9 w-9 items-center justify-center rounded-full border bg-[#09090D] font-mono text-[11px] font-semibold tabular-nums lg:relative lg:h-[52px] lg:w-[52px] lg:text-[13px]"
                  style={{
                    borderColor: `${stage.accent}80`,
                    color: stage.accent,
                  }}
                >
                  {stage.num}
                </div>

                <div className="lg:mt-7">
                  <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#736F82]">
                    {stage.meta}
                  </div>
                  <h3 className="mt-2 text-2xl font-semibold tracking-[-0.02em] text-[#F4F1F8]">
                    {stage.num} — {stage.title}
                  </h3>
                  <p className="mt-3 text-[14.5px] leading-[1.65] text-[#A5A1B1]">
                    {stage.caption}
                  </p>
                </div>
              </Reveal>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
