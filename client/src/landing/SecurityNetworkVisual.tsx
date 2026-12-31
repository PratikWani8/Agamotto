import { useEffect, useState } from 'react';
import { motion, useReducedMotion } from 'framer-motion';
import { Pause, Play, RotateCcw } from 'lucide-react';
import { EASE_EDITORIAL } from './motion';

interface TraceStep {
  code: string;
  label: string;
  detail: string;
  badge: string;
  tone: 'violet' | 'warning' | 'danger' | 'success';
}

const TRACE_STEPS: TraceStep[] = [
  {
    code: '01',
    label: 'External GitHub Issue #42',
    detail: 'Untrusted input ingested by Agent A',
    badge: 'TAINTED',
    tone: 'warning',
  },
  {
    code: '02',
    label: 'Agent A → fix_plan.md',
    detail: 'Write inherits source provenance',
    badge: 'PROPAGATE',
    tone: 'warning',
  },
  {
    code: '03',
    label: 'Agent B reads fix_plan.md',
    detail: 'Taint transfers across agent boundary',
    badge: 'TAINTED',
    tone: 'warning',
  },
  {
    code: '04',
    label: 'Sensitive transfer attempt',
    detail: 'TAINTED × HIGH blast radius (.env)',
    badge: 'EVALUATE',
    tone: 'violet',
  },
  {
    code: '05',
    label: 'Agamotto verification gate',
    detail: 'Blocked before execution proceeds',
    badge: 'REFUSE',
    tone: 'danger',
  },
];

function toneColor(tone: TraceStep['tone']) {
  switch (tone) {
    case 'danger':
      return '#F16F79';
    case 'warning':
      return '#E8B45D';
    case 'success':
      return '#48C99A';
    default:
      return '#8B78FF';
  }
}

export function SecurityNetworkVisual() {
  const prefersReduced = useReducedMotion();
  const [step, setStep] = useState(prefersReduced ? 4 : 0);
  const [playing, setPlaying] = useState(!prefersReduced);

  useEffect(() => {
    if (prefersReduced || !playing) return;
    const id = window.setInterval(() => {
      setStep((s) => (s + 1) % TRACE_STEPS.length);
    }, 2400);
    return () => window.clearInterval(id);
  }, [playing, prefersReduced]);

  const active = TRACE_STEPS[step];
  const isRefused = step >= 4;
  const isEval = step >= 3;
  const isAgentB = step >= 2;
  const isFile = step >= 1;

  return (
    <div className="relative w-full overflow-hidden rounded-2xl border border-[#292633] bg-[#111117]/80 backdrop-blur-md">
      {/* Top chrome bar */}
      <div className="flex items-center justify-between border-b border-[#292633] px-4 py-2.5 sm:px-5">
        <div className="flex items-center gap-2.5">
          <span
            className="h-2 w-2 rounded-full transition-colors duration-300"
            style={{ backgroundColor: toneColor(active.tone) }}
          />
          <span className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#A5A1B1]">
            Simulated Verification Trace
          </span>
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => setPlaying((p) => !p)}
            className="inline-flex h-7 w-7 items-center justify-center rounded-md border border-[#292633] text-[#A5A1B1] transition-colors hover:border-[#8B78FF]/60 hover:text-[#F4F1F8]"
            aria-label={playing ? 'Pause trace simulation' : 'Play trace simulation'}
          >
            {playing ? <Pause className="h-3 w-3" /> : <Play className="h-3 w-3" />}
          </button>
          <button
            type="button"
            onClick={() => {
              setStep(0);
              setPlaying(true);
            }}
            className="inline-flex h-7 w-7 items-center justify-center rounded-md border border-[#292633] text-[#A5A1B1] transition-colors hover:border-[#8B78FF]/60 hover:text-[#F4F1F8]"
            aria-label="Replay trace simulation"
          >
            <RotateCcw className="h-3 w-3" />
          </button>
        </div>
      </div>

      {/* SVG Network Diagram */}
      <div className="relative px-2 py-4 sm:px-4 sm:py-6">
        <div
          aria-hidden="true"
          className="pointer-events-none absolute left-1/2 top-1/2 h-48 w-48 -translate-x-1/2 -translate-y-1/2 rounded-full blur-3xl transition-colors duration-700"
          style={{
            background: isRefused
              ? 'rgba(241, 111, 121, 0.14)'
              : 'rgba(139, 120, 255, 0.14)',
          }}
        />

        <svg
          viewBox="0 0 640 310"
          className="relative z-10 h-auto w-full select-none"
          role="img"
          aria-label="Animated diagram showing untrusted GitHub issue taint flowing from Agent A through fix_plan.md to Agent B, intercepted and refused by Agamotto."
        >
          <defs>
            <linearGradient id="ag-line-taint" x1="0%" y1="0%" x2="100%" y2="0%">
              <stop offset="0%" stopColor="#E8B45D" stopOpacity="0.85" />
              <stop offset="100%" stopColor="#F16F79" stopOpacity="0.85" />
            </linearGradient>
            <linearGradient id="ag-line-violet" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stopColor="#8B78FF" stopOpacity="0.9" />
              <stop offset="100%" stopColor="#B9A9FF" stopOpacity="0.35" />
            </linearGradient>
          </defs>

          {/* Subtle architectural concentric ring around central Agamotto gate */}
          <circle
            cx="320"
            cy="228"
            r="68"
            fill="none"
            stroke="#292633"
            strokeDasharray="3 6"
          />
          <motion.circle
            cx="320"
            cy="228"
            r="52"
            fill="none"
            stroke={isRefused ? '#F16F79' : '#8B78FF'}
            strokeWidth="1"
            strokeOpacity={isEval ? 0.55 : 0.22}
            animate={
              prefersReduced
                ? undefined
                : { scale: isEval ? [1, 1.08, 1] : 1, opacity: isEval ? [0.3, 0.75, 0.3] : 0.2 }
            }
            transition={{ duration: 2.2, repeat: Infinity, ease: 'easeInOut' }}
            style={{ transformOrigin: '320px 228px' }}
          />

          {/* Connector 1: Issue #42 -> Agent A */}
          <path
            d="M 142 64 L 222 64"
            stroke={step >= 0 ? '#E8B45D' : '#292633'}
            strokeWidth="1.5"
            strokeOpacity={step >= 0 ? 0.85 : 0.5}
          />
          {!prefersReduced && step === 0 && (
            <motion.circle
              r="3.5"
              fill="#E8B45D"
              initial={{ cx: 142, cy: 64 }}
              animate={{ cx: 222, cy: 64 }}
              transition={{ duration: 1.2, repeat: Infinity, ease: 'linear' }}
            />
          )}

          {/* Direct clean connector: Agent A -> fix_plan.md */}
          <path
            d="M 318 64 L 398 64"
            stroke={isFile ? '#E8B45D' : '#292633'}
            strokeWidth="1.5"
            strokeOpacity={isFile ? 0.9 : 0.4}
          />
          {!prefersReduced && step === 1 && (
            <motion.circle
              r="3.5"
              fill="#E8B45D"
              initial={{ cx: 318, cy: 64 }}
              animate={{ cx: 398, cy: 64 }}
              transition={{ duration: 1.1, repeat: Infinity, ease: 'linear' }}
            />
          )}

          {/* Connector 3: fix_plan.md -> Agent B */}
          <path
            d="M 508 64 L 548 64 C 566 64, 566 136, 520 136 L 478 136"
            fill="none"
            stroke={isAgentB ? 'url(#ag-line-taint)' : '#292633'}
            strokeWidth="1.5"
            strokeOpacity={isAgentB ? 0.95 : 0.45}
          />
          {!prefersReduced && step === 2 && (
            <motion.circle
              r="3.5"
              fill="#E8B45D"
              initial={{ cx: 508, cy: 64 }}
              animate={{ cx: [508, 554, 554, 478], cy: [64, 64, 136, 136] }}
              transition={{ duration: 1.5, repeat: Infinity, ease: 'easeInOut' }}
            />
          )}

          {/* Connector 4: Agent B -> Agamotto Verification Gate */}
          <path
            d="M 418 158 L 368 202"
            fill="none"
            stroke={isEval ? (isRefused ? '#F16F79' : '#8B78FF') : '#292633'}
            strokeWidth="1.75"
            strokeOpacity={isEval ? 0.95 : 0.45}
          />
          {/* Subtle lineage feed from Agent A to Agamotto */}
          <path
            d="M 270 86 L 298 190"
            fill="none"
            stroke="url(#ag-line-violet)"
            strokeWidth="1.2"
            strokeDasharray="3 5"
            strokeOpacity={isFile ? 0.55 : 0.25}
          />

          {/* Blocked outbound vector from Agamotto -> .env Exfil */}
          <path
            d="M 264 228 L 160 228"
            fill="none"
            stroke={isRefused ? '#F16F79' : '#292633'}
            strokeWidth="1.5"
            strokeDasharray="4 4"
            strokeOpacity={isRefused ? 0.7 : 0.4}
          />

          {/* Node: GitHub Issue #42 */}
          <g>
            <rect
              x="22"
              y="38"
              width="120"
              height="52"
              rx="10"
              fill="#14131C"
              stroke={step === 0 ? '#E8B45D' : '#292633'}
              strokeWidth={step === 0 ? 1.6 : 1}
            />
            <text x="34" y="59" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="9.5" letterSpacing="0.08em">
              EXT SOURCE
            </text>
            <text x="34" y="76" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">
              GitHub Issue #42
            </text>
          </g>

          {/* Node: Agent A (Claude Code) */}
          <g>
            <rect
              x="222"
              y="38"
              width="96"
              height="52"
              rx="10"
              fill="#14131C"
              stroke={step === 1 ? '#E8B45D' : step >= 0 ? '#8B78FF' : '#292633'}
              strokeWidth={step === 1 ? 1.6 : 1}
            />
            <text x="234" y="59" fill="#B9A9FF" fontFamily="JetBrains Mono, monospace" fontSize="9.5" letterSpacing="0.08em">
              AGENT A
            </text>
            <text x="234" y="76" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">
              Claude Code
            </text>
          </g>

          {/* Node: fix_plan.md */}
          <g>
            <rect
              x="398"
              y="38"
              width="110"
              height="52"
              rx="10"
              fill="#14131C"
              stroke={isFile ? '#E8B45D' : '#292633'}
              strokeWidth={step === 1 || step === 2 ? 1.6 : 1}
            />
            <text x="410" y="59" fill={isFile ? '#E8B45D' : '#736F82'} fontFamily="JetBrains Mono, monospace" fontSize="9.5" letterSpacing="0.08em">
              {isFile ? 'FILE · TAINTED' : 'FILE'}
            </text>
            <text x="410" y="76" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="11" fontWeight="500">
              fix_plan.md
            </text>
          </g>

          {/* Node: Agent B (Antigravity) */}
          <g>
            <rect
              x="360"
              y="114"
              width="126"
              height="50"
              rx="10"
              fill="#14131C"
              stroke={isAgentB ? '#F16F79' : '#292633'}
              strokeWidth={step === 2 || step === 3 ? 1.6 : 1}
            />
            <text x="372" y="134" fill={isAgentB ? '#F16F79' : '#A5A1B1'} fontFamily="JetBrains Mono, monospace" fontSize="9" letterSpacing="0.06em">
              {isAgentB ? 'AGENT B · TAINTED' : 'AGENT B'}
            </text>
            <text x="372" y="150" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">
              Antigravity
            </text>
          </g>

          {/* Central Node: Agamotto Gate */}
          <g>
            <rect
              x="252"
              y="194"
              width="136"
              height="68"
              rx="14"
              fill="#161422"
              stroke={isRefused ? '#F16F79' : '#8B78FF'}
              strokeWidth={isEval ? 1.8 : 1.2}
            />
            <text
              x="320"
              y="218"
              textAnchor="middle"
              fill="#B9A9FF"
              fontFamily="JetBrains Mono, monospace"
              fontSize="9.5"
              letterSpacing="0.16em"
            >
              AGAMOTTO GATE
            </text>
            <text
              x="320"
              y="241"
              textAnchor="middle"
              fill={isRefused ? '#F16F79' : '#F4F1F8'}
              fontFamily="JetBrains Mono, monospace"
              fontSize="15"
              fontWeight="600"
              letterSpacing="0.12em"
            >
              {isRefused ? 'REFUSE' : isEval ? 'VERIFYING' : 'MONITOR'}
            </text>
          </g>

          {/* Node: Protected Target (.env -> external) */}
          <g>
            <rect
              x="22"
              y="202"
              width="138"
              height="52"
              rx="10"
              fill="#14131C"
              stroke={isRefused ? '#F16F79' : '#292633'}
              strokeWidth={isRefused ? 1.4 : 1}
              strokeDasharray={isRefused ? '4 3' : undefined}
            />
            <text x="34" y="223" fill={isRefused ? '#F16F79' : '#736F82'} fontFamily="JetBrains Mono, monospace" fontSize="9.5" letterSpacing="0.08em">
              {isRefused ? 'BLOCKED ACTION' : 'HIGH BLAST RADIUS'}
            </text>
            <text x="34" y="240" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="11">
              curl @.env → ext
            </text>
          </g>

          {/* Stop slash when refused */}
          {isRefused && (
            <motion.g
              initial={{ opacity: 0, scale: 0.7 }}
              animate={{ opacity: 1, scale: 1 }}
              transition={{ duration: 0.3, ease: EASE_EDITORIAL }}
              style={{ transformOrigin: '212px 228px' }}
            >
              <circle cx="212" cy="228" r="11" fill="#09090D" stroke="#F16F79" strokeWidth="1.5" />
              <path d="M207 223L217 233M217 223L207 233" stroke="#F16F79" strokeWidth="1.6" strokeLinecap="round" />
            </motion.g>
          )}
        </svg>
      </div>

      {/* Bottom active step readout */}
      <div className="border-t border-[#292633] bg-[#0D0D13]/90 px-4 py-3.5 sm:px-5">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div className="min-w-0">
            <div className="flex items-center gap-2.5">
              <span className="font-mono text-[11px] text-[#8B78FF] tabular-nums">{active.code}</span>
              <span className="text-[13px] font-semibold text-[#F4F1F8] truncate">
                {active.label}
              </span>
              <span
                className="rounded-full px-2 py-0.5 font-mono text-[9.5px] font-semibold tracking-[0.12em]"
                style={{
                  color: toneColor(active.tone),
                  backgroundColor: `${toneColor(active.tone)}18`,
                  border: `1px solid ${toneColor(active.tone)}40`,
                }}
              >
                {active.badge}
              </span>
            </div>
            <p className="mt-0.5 text-[12px] text-[#A5A1B1]">{active.detail}</p>
          </div>

          <div className="flex items-center gap-1.5" role="tablist" aria-label="Simulation steps">
            {TRACE_STEPS.map((s, idx) => (
              <button
                key={s.code}
                type="button"
                role="tab"
                aria-selected={step === idx}
                aria-label={`Jump to step ${s.code}: ${s.label}`}
                onClick={() => {
                  setStep(idx);
                  setPlaying(false);
                }}
                className="h-1.5 rounded-full transition-all duration-300"
                style={{
                  width: step === idx ? 26 : 10,
                  backgroundColor: step === idx ? toneColor(s.tone) : '#292633',
                }}
              />
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
