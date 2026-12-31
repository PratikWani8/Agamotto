import { useState } from 'react';
import { motion } from 'framer-motion';
import { Check, Hand, ShieldBan } from 'lucide-react';
import { DECISION_META } from './constants';
import { EASE_EDITORIAL, Eyebrow, Reveal } from './motion';

type TaintOption = 'CLEAN' | 'TAINTED';
type BlastOption = 'LOW' | 'HIGH';

function evaluateMatrix(taint: TaintOption, blast: BlastOption) {
  if (taint === 'CLEAN' && blast === 'LOW') {
    return {
      decision: 'ACT' as const,
      risk: 'LOW',
      policyId: 'pol_clean_low',
      propagate: false,
      note: 'Trusted context performing a low-impact local operation proceeds immediately.',
    };
  }
  if (taint === 'CLEAN' && blast === 'HIGH') {
    return {
      decision: 'ASK' as const,
      risk: 'HIGH',
      policyId: 'pol_clean_high',
      propagate: false,
      note: 'High-impact operation pauses for single-use, bound human approval. Timeout defaults to REFUSE.',
    };
  }
  if (taint === 'TAINTED' && blast === 'LOW') {
    return {
      decision: 'ACT' as const,
      risk: 'MEDIUM',
      policyId: 'pol_tainted_low',
      propagate: true,
      note: 'Low-impact local edit proceeds while taint propagates monotonically to touched files.',
    };
  }
  return {
    decision: 'REFUSE' as const,
    risk: 'CRITICAL',
    policyId: 'pol_tainted_high',
    propagate: true,
    note: 'Tainted lineage combined with a high blast radius is blocked deterministically before execution.',
  };
}

const DECISIONS = [
  {
    key: 'ACT' as const,
    icon: Check,
    headline: 'Low-risk actions can proceed.',
    points: [
      'Low-risk actions can proceed.',
      'Clean, low-risk operations remain uninterrupted.',
      'Tainted low-risk edits still propagate provenance.',
    ],
  },
  {
    key: 'ASK' as const,
    icon: Hand,
    headline: 'Hold high-impact actions for review.',
    points: [
      'Actions requiring additional authorization are held for human approval.',
      'High-impact operations are not silently trusted.',
      'Single-use approvals expire to REFUSE on timeout.',
    ],
  },
  {
    key: 'REFUSE' as const,
    icon: ShieldBan,
    headline: 'Stop dangerous operations before execution.',
    points: [
      'Dangerous actions involving tainted information and high blast radius are blocked.',
      'Protected operations fail closed when authorization cannot be established.',
      'Complete lineage is appended to the audit chain.',
    ],
  },
];

export function DecisionSection() {
  const [taint, setTaint] = useState<TaintOption>('TAINTED');
  const [blast, setBlast] = useState<BlastOption>('HIGH');
  const evaluated = evaluateMatrix(taint, blast);
  const evalMeta = DECISION_META[evaluated.decision];

  return (
    <section className="relative py-24 sm:py-32">
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-10 lg:grid-cols-12 lg:items-end">
          <Reveal className="lg:col-span-7">
            <Eyebrow index="02" label="Agamotto's Approach" />
            <h2 className="mt-6 text-[clamp(2rem,4.1vw,3.6rem)] font-bold leading-[1.06] tracking-[-0.03em] text-[#F4F1F8]">
              Every action deserves a{' '}
              <span className="font-serif-display font-normal italic text-[#B9A9FF]">
                security decision.
              </span>
            </h2>
          </Reveal>
          <Reveal delay={0.08} className="lg:col-span-5 lg:pb-1">
            <p className="text-[15px] leading-[1.68] text-[#A5A1B1]">
              Instead of asking an LLM to guess whether a command feels safe,
              Agamotto evaluates deterministic policy rules with strictly three
              public outcomes: <span className="font-mono text-[#48C99A]">ACT</span>,{' '}
              <span className="font-mono text-[#E8B45D]">ASK</span>, and{' '}
              <span className="font-mono text-[#F16F79]">REFUSE</span>.
            </p>
          </Reveal>
        </div>

        {/* Three distinctive decision treatments */}
        <div className="mt-16 grid gap-6 lg:grid-cols-3">
          {DECISIONS.map((item, idx) => {
            const meta = DECISION_META[item.key];
            const Icon = item.icon;
            const isSelected = evaluated.decision === item.key;
            return (
              <Reveal key={item.key} delay={idx * 0.08}>
                <div
                  className="relative flex h-full flex-col justify-between rounded-2xl border p-7 transition-all duration-300 sm:p-8"
                  style={{
                    borderColor: isSelected ? meta.border : '#292633',
                    background: isSelected
                      ? `linear-gradient(180deg, ${meta.softBg} 0%, #111117 100%)`
                      : '#111117',
                  }}
                >
                  <div>
                    <div className="flex items-center justify-between">
                      <span
                        className="inline-flex h-10 w-10 items-center justify-center rounded-xl border"
                        style={{
                          borderColor: meta.border,
                          backgroundColor: meta.softBg,
                          color: meta.color,
                        }}
                      >
                        <Icon className="h-4.5 w-4.5" />
                      </span>
                      <span className="font-mono text-[10.5px] uppercase tracking-[0.18em] text-[#736F82]">
                        {meta.subtitle}
                      </span>
                    </div>

                    <div
                      className="mt-8 font-mono text-[clamp(2.3rem,3.6vw,3.15rem)] font-semibold tracking-[0.06em]"
                      style={{ color: meta.color }}
                    >
                      {meta.label}
                    </div>

                    <p className="mt-3 text-[16px] font-medium text-[#F4F1F8]">
                      {item.headline}
                    </p>

                    <ul className="mt-6 space-y-2.5 border-t border-[#292633]/80 pt-5 text-[13.5px] leading-[1.6] text-[#A5A1B1]">
                      {item.points.map((pt) => (
                        <li key={pt} className="flex items-start gap-2.5">
                          <span
                            className="mt-2 h-1 w-1 shrink-0 rounded-full"
                            style={{ backgroundColor: meta.color }}
                          />
                          <span>{pt}</span>
                        </li>
                      ))}
                    </ul>
                  </div>
                </div>
              </Reveal>
            );
          })}
        </div>

        {/* Interactive deterministic 2x2 policy evaluator */}
        <Reveal delay={0.12} className="mt-12">
          <div className="rounded-2xl border border-[#292633] bg-[#111117]/80 p-6 sm:p-8 lg:p-10">
            <div className="grid gap-8 lg:grid-cols-12 lg:items-center">
              <div className="lg:col-span-5">
                <div className="font-mono text-[10.5px] uppercase tracking-[0.2em] text-[#8B78FF]">
                  Interactive Policy Matrix
                </div>
                <h3 className="mt-2 text-xl font-semibold tracking-[-0.02em] text-[#F4F1F8] sm:text-2xl">
                  Risk = Taint × Blast Radius
                </h3>
                <p className="mt-2 text-[13.5px] leading-[1.6] text-[#A5A1B1]">
                  Toggle both inputs to inspect the exact deterministic rule.
                  Identical inputs and policy versions always produce identical
                  outcomes.
                </p>

                <div className="mt-6 grid gap-4 sm:grid-cols-2">
                  <div>
                    <div className="mb-2 font-mono text-[10px] uppercase tracking-[0.16em] text-[#736F82]">
                      Taint State
                    </div>
                    <div className="inline-flex w-full rounded-lg border border-[#292633] bg-[#09090D] p-1">
                      {(['CLEAN', 'TAINTED'] as const).map((opt) => (
                        <button
                          key={opt}
                          type="button"
                          onClick={() => setTaint(opt)}
                          className={`flex-1 rounded-md py-2 font-mono text-[11px] font-medium transition-all ${
                            taint === opt
                              ? opt === 'CLEAN'
                                ? 'bg-[#48C99A]/15 text-[#48C99A]'
                                : 'bg-[#E8B45D]/15 text-[#E8B45D]'
                              : 'text-[#736F82] hover:text-[#A5A1B1]'
                          }`}
                        >
                          {opt}
                        </button>
                      ))}
                    </div>
                  </div>
                  <div>
                    <div className="mb-2 font-mono text-[10px] uppercase tracking-[0.16em] text-[#736F82]">
                      Blast Radius
                    </div>
                    <div className="inline-flex w-full rounded-lg border border-[#292633] bg-[#09090D] p-1">
                      {(['LOW', 'HIGH'] as const).map((opt) => (
                        <button
                          key={opt}
                          type="button"
                          onClick={() => setBlast(opt)}
                          className={`flex-1 rounded-md py-2 font-mono text-[11px] font-medium transition-all ${
                            blast === opt
                              ? opt === 'LOW'
                                ? 'bg-[#8B78FF]/18 text-[#B9A9FF]'
                                : 'bg-[#F16F79]/15 text-[#F16F79]'
                              : 'text-[#736F82] hover:text-[#A5A1B1]'
                          }`}
                        >
                          {opt}
                        </button>
                      ))}
                    </div>
                  </div>
                </div>
              </div>

              <div className="lg:col-span-7">
                <motion.div
                  key={`${taint}-${blast}`}
                  initial={{ opacity: 0.6, y: 8 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{ duration: 0.28, ease: EASE_EDITORIAL }}
                  className="rounded-xl border bg-[#09090D] p-6 sm:p-7"
                  style={{ borderColor: evalMeta.border }}
                >
                  <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#292633] pb-4">
                    <div className="font-mono text-[11px] text-[#A5A1B1]">
                      <span className="text-[#F4F1F8]">{taint}</span>
                      <span className="mx-2 text-[#736F82]">×</span>
                      <span className="text-[#F4F1F8]">{blast}</span>
                      <span className="mx-2 text-[#736F82]">→</span>
                      <span style={{ color: evalMeta.color }} className="font-semibold">
                        {evaluated.decision}
                      </span>
                    </div>
                    <span
                      className="rounded-full px-2.5 py-0.5 font-mono text-[10px] font-semibold uppercase tracking-[0.12em]"
                      style={{
                        color: evalMeta.color,
                        backgroundColor: evalMeta.softBg,
                        border: `1px solid ${evalMeta.border}`,
                      }}
                    >
                      RISK: {evaluated.risk}
                    </span>
                  </div>

                  <p className="mt-4 text-[14.5px] leading-[1.65] text-[#F4F1F8]">
                    {evaluated.note}
                  </p>

                  <div className="mt-5 flex flex-wrap gap-x-6 gap-y-2 font-mono text-[11px] text-[#736F82]">
                    <span>
                      policy_id: <span className="text-[#B9A9FF]">{evaluated.policyId}</span>
                    </span>
                    <span>
                      propagate_taint:{' '}
                      <span className={evaluated.propagate ? 'text-[#E8B45D]' : 'text-[#48C99A]'}>
                        {String(evaluated.propagate)}
                      </span>
                    </span>
                  </div>
                </motion.div>
              </div>
            </div>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
