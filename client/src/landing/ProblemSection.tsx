import { Eyebrow, Reveal } from './motion';

interface EditorialProblem {
  index: string;
  title: string;
  summary: string;
  vectors: string[];
  accent: string;
  diagram: React.ReactNode;
}

const PROBLEMS: EditorialProblem[] = [
  {
    index: '01',
    title: 'Untrusted Instructions',
    summary:
      'Malicious instructions can enter through issues, documentation, pull requests, and external content.',
    vectors: ['GitHub issues', 'PR comments', 'External docs & APIs'],
    accent: '#E8B45D',
    diagram: (
      <svg viewBox="0 0 280 96" className="h-24 w-full" aria-hidden="true">
        <rect x="6" y="26" width="84" height="44" rx="8" fill="#14131C" stroke="#E8B45D" strokeOpacity="0.65" />
        <text x="16" y="45" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="8">ISSUE #42</text>
        <text x="16" y="60" fill="#A5A1B1" fontFamily="JetBrains Mono, monospace" fontSize="8">hidden prompt</text>
        <path d="M90 48 L142 48" stroke="#E8B45D" strokeDasharray="4 4" strokeWidth="1.4" className="ag-dash-animate" />
        <circle cx="142" cy="48" r="3" fill="#E8B45D" />
        <rect x="148" y="20" width="124" height="56" rx="8" fill="#14131C" stroke="#292633" />
        <text x="160" y="42" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="10.5" fontWeight="600">Agent Context</text>
        <text x="160" y="60" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="8.5">status: TAINTED</text>
      </svg>
    ),
  },
  {
    index: '02',
    title: 'Cross-Agent Contamination',
    summary:
      'One agent can unknowingly pass untrusted information to another through files and shared context.',
    vectors: ['Shared markdown plans', 'Generated patches', 'Multi-agent handoffs'],
    accent: '#B9A9FF',
    diagram: (
      <svg viewBox="0 0 280 96" className="h-24 w-full" aria-hidden="true">
        <rect x="6" y="28" width="66" height="40" rx="8" fill="#14131C" stroke="#8B78FF" strokeOpacity="0.7" />
        <text x="17" y="51" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="9">AGENT A</text>
        <path d="M72 48 L104 48" stroke="#E8B45D" strokeWidth="1.4" />
        <rect x="104" y="22" width="72" height="52" rx="8" fill="#171522" stroke="#E8B45D" strokeOpacity="0.8" />
        <text x="115" y="44" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="8.5">plan.md</text>
        <text x="115" y="60" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="7.5">inherited</text>
        <path d="M176 48 L208 48" stroke="#F16F79" strokeWidth="1.4" />
        <rect x="208" y="28" width="66" height="40" rx="8" fill="#14131C" stroke="#F16F79" strokeOpacity="0.75" />
        <text x="219" y="51" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="9">AGENT B</text>
      </svg>
    ),
  },
  {
    index: '03',
    title: 'Dangerous Actions',
    summary:
      'Sensitive file access, destructive commands, and data exfiltration can happen if actions are not properly verified.',
    vectors: ['.env & key reads', 'Outbound transfers', 'Unsafe shell commands'],
    accent: '#F16F79',
    diagram: (
      <svg viewBox="0 0 280 96" className="h-24 w-full" aria-hidden="true">
        <rect x="6" y="24" width="100" height="48" rx="8" fill="#14131C" stroke="#292633" />
        <text x="18" y="45" fill="#A5A1B1" fontFamily="JetBrains Mono, monospace" fontSize="8">READ .env</text>
        <text x="18" y="60" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="8">POST ext-host</text>
        <path d="M106 48 L158 48" stroke="#F16F79" strokeWidth="1.5" strokeDasharray="3 4" className="ag-dash-animate" />
        <circle cx="158" cy="48" r="10" fill="#09090D" stroke="#F16F79" strokeWidth="1.4" />
        <path d="M154 44 L162 52 M162 44 L154 52" stroke="#F16F79" strokeWidth="1.5" strokeLinecap="round" />
        <rect x="180" y="28" width="92" height="40" rx="8" fill="#14131C" stroke="#F16F79" strokeOpacity="0.4" strokeDasharray="4 3" />
        <text x="195" y="51" fill="#F16F79" fontFamily="JetBrains Mono, monospace" fontSize="9">EXFIL BLOCKED</text>
      </svg>
    ),
  },
];

export function ProblemSection() {
  return (
    <section
      id="product"
      className="relative py-24 sm:py-32"
    >
      <div className="ag-editorial-rule absolute inset-x-0 top-0" aria-hidden="true" />
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-10 lg:grid-cols-12 lg:items-end">
          <Reveal className="lg:col-span-8">
            <Eyebrow index="01" label="The Problem" />
            <h2 className="mt-6 text-[clamp(2rem,4.1vw,3.6rem)] font-bold leading-[1.06] tracking-[-0.03em] text-[#F4F1F8]">
              AI agents are becoming powerful.{' '}
              <span className="font-serif-display font-normal italic text-[#A5A1B1]">
                Their security boundaries aren&apos;t keeping up.
              </span>
            </h2>
          </Reveal>
          <Reveal delay={0.1} className="lg:col-span-4 lg:pb-2">
            <p className="text-[14.5px] leading-[1.68] text-[#A5A1B1]">
              Agents read repositories, call tools, modify code, and run shell
              commands. Without independent provenance tracking, a single
              untrusted input silently compromises the whole workflow.
            </p>
          </Reveal>
        </div>

        {/* Three editorial horizontal compositions separated by hairlines */}
        <div className="mt-16 divide-y divide-[#292633] border-y border-[#292633]">
          {PROBLEMS.map((item, idx) => (
            <Reveal
              key={item.index}
              delay={idx * 0.08}
              className="group grid items-center gap-8 py-10 sm:py-12 lg:grid-cols-12 lg:gap-10"
            >
              <div className="flex items-baseline gap-5 lg:col-span-5">
                <span
                  className="font-mono text-[12px] tracking-[0.14em] tabular-nums"
                  style={{ color: item.accent }}
                >
                  {item.index}
                </span>
                <h3 className="text-[clamp(1.5rem,2.4vw,2.15rem)] font-semibold tracking-[-0.025em] text-[#F4F1F8] transition-colors group-hover:text-[#B9A9FF]">
                  {item.title}
                </h3>
              </div>

              <div className="lg:col-span-4">
                <p className="text-[15px] leading-[1.65] text-[#A5A1B1]">
                  {item.summary}
                </p>
                <div className="mt-4 flex flex-wrap gap-x-4 gap-y-1.5 font-mono text-[10.5px] uppercase tracking-[0.12em] text-[#736F82]">
                  {item.vectors.map((vec) => (
                    <span key={vec} className="inline-flex items-center gap-1.5">
                      <span
                        className="h-1 w-1 rounded-full"
                        style={{ backgroundColor: item.accent }}
                      />
                      {vec}
                    </span>
                  ))}
                </div>
              </div>

              <div className="lg:col-span-3">
                <div className="rounded-xl border border-[#292633]/90 bg-[#09090D]/70 p-2">
                  {item.diagram}
                </div>
              </div>
            </Reveal>
          ))}
        </div>
      </div>
    </section>
  );
}
