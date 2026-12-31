import { Database, Lock, Scale, ScrollText } from 'lucide-react';
import { Eyebrow, Reveal } from './motion';

const COMPONENTS = [
  {
    index: '01',
    title: 'Hook & Interception Layer',
    status: 'Implemented (Agent Hooks)',
    statusTone: 'available' as const,
    icon: Lock,
    description:
      'Integrates with supported AI coding agents and captures protected operations via PreToolUse hooks and the local agamotto-hook CLI bridge.',
    detail: 'Scope note: intercepts agent hook lifecycles, not arbitrary OS syscalls.',
  },
  {
    index: '02',
    title: 'Shared State & Lineage Store',
    status: 'Implemented (redb + Atlas sync)',
    statusTone: 'available' as const,
    icon: Database,
    description:
      'Authoritative local redb ledger stores session taint, file provenance, and approvals offline. Optional MongoDB Atlas mirrors redacted metadata asynchronously.',
    detail: 'Never uploads source code, .env contents, or secrets.',
  },
  {
    index: '03',
    title: 'Deterministic Policy Engine',
    status: 'Implemented',
    statusTone: 'available' as const,
    icon: Scale,
    description:
      'Evaluates Risk = Taint × Blast Radius deterministically and emits ACT, ASK, or REFUSE. Missing policies or ledger errors fail closed.',
    detail: 'Zero LLM involvement in enforcement decisions.',
  },
  {
    index: '04',
    title: 'Tamper-Evident Audit Logger',
    status: 'Implemented',
    statusTone: 'available' as const,
    icon: ScrollText,
    description:
      'Append-only SHA-256 hash-chained event history with integrity verification endpoint (GET /api/v1/audit-events/verify).',
    detail: 'Tamper-evident (detects mutation), not hardware tamper-proof.',
  },
];

export function ArchitectureSection() {
  return (
    <section
      id="security"
      className="relative py-24 sm:py-32"
    >
      <div className="ag-editorial-rule absolute inset-x-0 top-0" aria-hidden="true" />
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-10 lg:grid-cols-12 lg:items-end">
          <Reveal className="lg:col-span-8">
            <Eyebrow index="05" label="Security Architecture" />
            <h2 className="mt-6 text-[clamp(2rem,4.1vw,3.6rem)] font-bold leading-[1.06] tracking-[-0.03em] text-[#F4F1F8]">
              Four components.{' '}
              <span className="font-serif-display font-normal italic text-[#B9A9FF]">
                One security boundary.
              </span>
            </h2>
          </Reveal>
          <Reveal delay={0.1} className="lg:col-span-4 lg:pb-1">
            <p className="text-[14.5px] leading-[1.68] text-[#A5A1B1]">
              Local-first by design: enforcement never waits on cloud database
              availability and binds strictly to loopback by default.
            </p>
          </Reveal>
        </div>

        {/* Clean SVG layered boundary diagram */}
        <Reveal delay={0.1} className="mt-14">
          <div className="rounded-2xl border border-[#292633] bg-[#09090D] p-5 sm:p-8">
            <svg
              viewBox="0 0 960 220"
              className="h-auto w-full"
              role="img"
              aria-label="Layered architecture diagram showing Agent Hooks connecting into the local Agamotto Security Boundary containing Interception, State & Lineage, Policy Engine, and Audit Logger, with optional async redacted sync to MongoDB Atlas."
            >
              {/* Outer Trust Boundary */}
              <rect
                x="210"
                y="18"
                width="540"
                height="184"
                rx="16"
                fill="rgba(139, 120, 255, 0.04)"
                stroke="#8B78FF"
                strokeOpacity="0.45"
                strokeDasharray="6 5"
              />
              <text
                x="230"
                y="40"
                fill="#B9A9FF"
                fontFamily="JetBrains Mono, monospace"
                fontSize="10"
                letterSpacing="0.14em"
              >
                LOCAL LOOPBACK SECURITY BOUNDARY (127.0.0.1:8000)
              </text>

              {/* Left: AI Coding Agents */}
              <rect x="20" y="54" width="144" height="112" rx="12" fill="#111117" stroke="#292633" />
              <text x="92" y="79" textAnchor="middle" fill="#A5A1B1" fontFamily="JetBrains Mono, monospace" fontSize="9.5" letterSpacing="0.12em">
                CODING AGENTS
              </text>
              <rect x="34" y="92" width="116" height="26" rx="6" fill="#161520" stroke="#292633" />
              <text x="92" y="109" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11">Claude Code</text>
              <rect x="34" y="126" width="116" height="26" rx="6" fill="#161520" stroke="#292633" />
              <text x="92" y="143" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11">Antigravity</text>

              {/* Arrow Agents -> Boundary */}
              <path d="M164 110 L226 110" stroke="#8B78FF" strokeWidth="1.5" />
              <polygon points="226,106 234,110 226,114" fill="#8B78FF" />

              {/* Inner 4 components */}
              <rect x="234" y="64" width="112" height="106" rx="10" fill="#14131C" stroke="#292633" />
              <text x="290" y="88" textAnchor="middle" fill="#8B78FF" fontFamily="JetBrains Mono, monospace" fontSize="9">01</text>
              <text x="290" y="112" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Hook &amp;</text>
              <text x="290" y="128" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Interception</text>
              <text x="290" y="150" textAnchor="middle" fill="#736F82" fontFamily="JetBrains Mono, monospace" fontSize="8.5">PreToolUse</text>

              <path d="M346 117 L364 117" stroke="#A5A1B1" strokeOpacity="0.6" strokeWidth="1.2" />

              <rect x="364" y="64" width="112" height="106" rx="10" fill="#14131C" stroke="#292633" />
              <text x="420" y="88" textAnchor="middle" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="9">02</text>
              <text x="420" y="112" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">State &amp;</text>
              <text x="420" y="128" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Lineage Store</text>
              <text x="420" y="150" textAnchor="middle" fill="#736F82" fontFamily="JetBrains Mono, monospace" fontSize="8.5">redb ledger</text>

              <path d="M476 117 L494 117" stroke="#A5A1B1" strokeOpacity="0.6" strokeWidth="1.2" />

              <rect x="494" y="64" width="112" height="106" rx="10" fill="#171526" stroke="#8B78FF" strokeOpacity="0.65" />
              <text x="550" y="88" textAnchor="middle" fill="#B9A9FF" fontFamily="JetBrains Mono, monospace" fontSize="9">03</text>
              <text x="550" y="112" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Deterministic</text>
              <text x="550" y="128" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Policy Engine</text>
              <text x="550" y="150" textAnchor="middle" fill="#48C99A" fontFamily="JetBrains Mono, monospace" fontSize="8.5">ACT·ASK·REFUSE</text>

              <path d="M606 117 L624 117" stroke="#A5A1B1" strokeOpacity="0.6" strokeWidth="1.2" />

              <rect x="624" y="64" width="106" height="106" rx="10" fill="#14131C" stroke="#292633" />
              <text x="677" y="88" textAnchor="middle" fill="#48C99A" fontFamily="JetBrains Mono, monospace" fontSize="9">04</text>
              <text x="677" y="112" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Audit</text>
              <text x="677" y="128" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="11.5" fontWeight="600">Logger</text>
              <text x="677" y="150" textAnchor="middle" fill="#736F82" fontFamily="JetBrains Mono, monospace" fontSize="8.5">SHA-256 chain</text>

              {/* Dashed async arrow to Atlas + Console */}
              <path
                d="M730 110 L796 110"
                stroke="#48C99A"
                strokeOpacity="0.7"
                strokeWidth="1.4"
                strokeDasharray="4 4"
                className="ag-dash-animate"
              />
              <polygon points="796,106 804,110 796,114" fill="#48C99A" fillOpacity="0.75" />

              {/* Right: Optional Sync & Console */}
              <rect x="804" y="54" width="136" height="112" rx="12" fill="#111117" stroke="#292633" />
              <text x="872" y="79" textAnchor="middle" fill="#A5A1B1" fontFamily="JetBrains Mono, monospace" fontSize="9" letterSpacing="0.1em">
                OPTIONAL SYNC
              </text>
              <rect x="818" y="92" width="108" height="26" rx="6" fill="#161520" stroke="#292633" />
              <text x="872" y="109" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="10.5">MongoDB Atlas</text>
              <rect x="818" y="126" width="108" height="26" rx="6" fill="#161520" stroke="#292633" />
              <text x="872" y="143" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="10.5">Web Console</text>
              <text x="872" y="182" textAnchor="middle" fill="#736F82" fontFamily="JetBrains Mono, monospace" fontSize="8.5">
                redacted metadata only
              </text>
            </svg>
          </div>
        </Reveal>

        {/* Four component details */}
        <div className="mt-10 grid gap-5 md:grid-cols-2">
          {COMPONENTS.map((comp, idx) => {
            const Icon = comp.icon;
            return (
              <Reveal key={comp.index} delay={idx * 0.06}>
                <div className="flex h-full flex-col justify-between rounded-2xl border border-[#292633] bg-[#09090D]/75 p-6 sm:p-7">
                  <div>
                    <div className="flex items-center justify-between gap-3">
                      <div className="flex items-center gap-3">
                        <span className="flex h-9 w-9 items-center justify-center rounded-lg border border-[#292633] bg-[#111117] text-[#B9A9FF]">
                          <Icon className="h-4 w-4" />
                        </span>
                        <span className="font-mono text-[11px] text-[#8B78FF]">{comp.index}</span>
                      </div>
                      <span className="rounded-full border border-[#48C99A]/30 bg-[#48C99A]/10 px-2.5 py-0.5 font-mono text-[10px] tracking-[0.08em] text-[#48C99A]">
                        {comp.status}
                      </span>
                    </div>
                    <h3 className="mt-5 text-[18px] font-semibold tracking-[-0.015em] text-[#F4F1F8]">
                      {comp.title}
                    </h3>
                    <p className="mt-2.5 text-[14px] leading-[1.65] text-[#A5A1B1]">
                      {comp.description}
                    </p>
                  </div>
                  <div className="mt-5 border-t border-[#292633]/80 pt-3.5 font-mono text-[11px] text-[#736F82]">
                    {comp.detail}
                  </div>
                </div>
              </Reveal>
            );
          })}
        </div>
      </div>
    </section>
  );
}
