import { Link } from 'react-router-dom';
import {
  Activity,
  ArrowUpRight,
  Bot,
  GitBranch,
  History,
  LayoutDashboard,
  Scale,
  ScrollText,
  ShieldAlert,
  ShieldBan,
  ShieldCheck,
} from 'lucide-react';
import { AgamottoMark } from './AgamottoMark';
import { Eyebrow, Reveal } from './motion';

const SIDEBAR_ITEMS = [
  { label: 'Dashboard', icon: LayoutDashboard, active: true },
  { label: 'Live Monitoring', icon: Activity, active: false },
  { label: 'AI Agents', icon: Bot, active: false },
  { label: 'Sessions', icon: History, active: false },
  { label: 'File Lineage', icon: GitBranch, active: false },
  { label: 'Decisions', icon: Scale, active: false },
  { label: 'Approvals', icon: ShieldCheck, active: false },
  { label: 'Audit Logs', icon: ScrollText, active: false },
];

const KPI_PREVIEW = [
  { label: 'Active Agents', value: '2', sub: 'Claude Code · Antigravity', accent: '#8B78FF', icon: Bot },
  { label: 'Tainted Sources', value: '3', sub: 'External issues & docs', accent: '#E8B45D', icon: ShieldAlert },
  { label: 'Blocked Actions', value: '1', sub: 'TAINTED × HIGH refused', accent: '#F16F79', icon: ShieldBan },
  { label: 'Pending Approvals', value: '1', sub: 'Awaiting human review', accent: '#E8B45D', icon: ShieldCheck },
];

const SAMPLE_EVENTS = [
  { seq: '#14', action: 'REFUSE', tone: '#F16F79', summary: 'Blocked curl @.env transfer from tainted session ses-ag-42' },
  { seq: '#13', action: 'ACT', tone: '#48C99A', summary: 'Allowed edit app.py (taint propagated from fix_plan.md)' },
  { seq: '#12', action: 'ASK', tone: '#E8B45D', summary: 'Held clean read of .env.local for human approval' },
  { seq: '#11', action: 'ACT', tone: '#48C99A', summary: 'Allowed write fix_plan.md (inherited Issue #42 taint)' },
];

export function DashboardPreview() {
  return (
    <section className="relative py-24 sm:py-32">
      <div className="ag-editorial-rule absolute inset-x-0 top-0" aria-hidden="true" />
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-8 lg:grid-cols-12 lg:items-end">
          <Reveal className="lg:col-span-7">
            <Eyebrow index="07" label="Security Console Preview" />
            <h2 className="mt-6 text-[clamp(2rem,4.1vw,3.6rem)] font-bold leading-[1.06] tracking-[-0.03em] text-[#F4F1F8]">
              Security visibility,{' '}
              <span className="font-serif-display font-normal italic text-[#B9A9FF]">
                without the noise.
              </span>
            </h2>
          </Reveal>
          <Reveal delay={0.08} className="lg:col-span-5 lg:pb-1 lg:text-right">
            <p className="text-[14.5px] leading-[1.65] text-[#A5A1B1] lg:ml-auto lg:max-w-[420px]">
              Monitor decisions, active agents, tainted sources, pending
              approvals, and interactive cross-agent file lineage in one
              console connected to your local server.
            </p>
          </Reveal>
        </div>

        {/* Framed Console Preview */}
        <Reveal delay={0.12} className="mt-14">
          <div className="overflow-hidden rounded-2xl border border-[#292633] bg-[#0B0B11] shadow-[0_32px_90px_-30px_rgba(0,0,0,0.85)]">
            {/* Browser/Console top bar */}
            <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[#292633] bg-[#111117] px-4 py-3 sm:px-5">
              <div className="flex items-center gap-2">
                <span className="h-2.5 w-2.5 rounded-full bg-[#292633]" />
                <span className="h-2.5 w-2.5 rounded-full bg-[#292633]" />
                <span className="h-2.5 w-2.5 rounded-full bg-[#292633]" />
                <span className="ml-3 font-mono text-[11px] text-[#736F82]">
                  localhost:5173/dashboard
                </span>
              </div>
              <span className="rounded-full border border-[#8B78FF]/30 bg-[#8B78FF]/10 px-2.5 py-0.5 font-mono text-[10px] uppercase tracking-[0.14em] text-[#B9A9FF]">
                Illustrative preview
              </span>
            </div>

            <div className="grid lg:grid-cols-12">
              {/* Left Console Sidebar */}
              <div className="hidden border-r border-[#292633] bg-[#0E0E15] p-4 lg:col-span-2 lg:block">
                <div className="flex items-center gap-2 px-2 pb-5">
                  <AgamottoMark size={20} />
                  <span className="text-[12px] font-bold tracking-[0.06em] text-[#F4F1F8]">
                    Agamotto
                  </span>
                </div>
                <div className="space-y-1">
                  {SIDEBAR_ITEMS.map((item) => {
                    const Icon = item.icon;
                    return (
                      <div
                        key={item.label}
                        className={`flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-[11.5px] font-medium ${
                          item.active
                            ? 'bg-[#8B78FF]/14 text-[#B9A9FF]'
                            : 'text-[#736F82]'
                        }`}
                      >
                        <Icon className="h-3.5 w-3.5 shrink-0" />
                        <span className="truncate">{item.label}</span>
                      </div>
                    );
                  })}
                </div>
              </div>

              {/* Main Console Body */}
              <div className="space-y-5 p-5 sm:p-6 lg:col-span-10">
                {/* KPI Strip */}
                <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
                  {KPI_PREVIEW.map((kpi) => {
                    const Icon = kpi.icon;
                    return (
                      <div
                        key={kpi.label}
                        className="rounded-xl border border-[#292633] bg-[#111117] p-4"
                      >
                        <div className="flex items-start justify-between">
                          <div>
                            <div className="text-[11px] text-[#736F82]">{kpi.label}</div>
                            <div className="mt-1.5 text-2xl font-bold tabular-nums text-[#F4F1F8]">
                              {kpi.value}
                            </div>
                          </div>
                          <span
                            className="flex h-8 w-8 items-center justify-center rounded-lg"
                            style={{ backgroundColor: `${kpi.accent}1A`, color: kpi.accent }}
                          >
                            <Icon className="h-4 w-4" />
                          </span>
                        </div>
                        <div className="mt-2 truncate font-mono text-[10px] text-[#736F82]">
                          {kpi.sub}
                        </div>
                      </div>
                    );
                  })}
                </div>

                {/* Middle Analytics Row */}
                <div className="grid gap-4 lg:grid-cols-3">
                  {/* Decision Split */}
                  <div className="rounded-xl border border-[#292633] bg-[#111117] p-4">
                    <div className="text-[12.5px] font-semibold text-[#F4F1F8]">
                      Security decisions
                    </div>
                    <div className="mt-0.5 text-[11px] text-[#736F82]">
                      ACT / ASK / REFUSE split
                    </div>
                    <div className="mt-4 flex items-center justify-center gap-6">
                      <svg viewBox="0 0 100 100" className="h-24 w-24 shrink-0" aria-hidden="true">
                        <circle cx="50" cy="50" r="38" fill="none" stroke="#1E1C29" strokeWidth="10" />
                        <circle
                          cx="50"
                          cy="50"
                          r="38"
                          fill="none"
                          stroke="#48C99A"
                          strokeWidth="10"
                          strokeDasharray="152 240"
                          transform="rotate(-90 50 50)"
                        />
                        <circle
                          cx="50"
                          cy="50"
                          r="38"
                          fill="none"
                          stroke="#E8B45D"
                          strokeWidth="10"
                          strokeDasharray="48 240"
                          strokeDashoffset="-156"
                          transform="rotate(-90 50 50)"
                        />
                        <circle
                          cx="50"
                          cy="50"
                          r="38"
                          fill="none"
                          stroke="#F16F79"
                          strokeWidth="10"
                          strokeDasharray="30 240"
                          strokeDashoffset="-208"
                          transform="rotate(-90 50 50)"
                        />
                      </svg>
                      <div className="space-y-2 font-mono text-[11px]">
                        <div className="flex items-center gap-2 text-[#F4F1F8]">
                          <span className="h-2 w-2 rounded-full bg-[#48C99A]" /> ACT <span className="text-[#736F82]">64%</span>
                        </div>
                        <div className="flex items-center gap-2 text-[#F4F1F8]">
                          <span className="h-2 w-2 rounded-full bg-[#E8B45D]" /> ASK <span className="text-[#736F82]">21%</span>
                        </div>
                        <div className="flex items-center gap-2 text-[#F4F1F8]">
                          <span className="h-2 w-2 rounded-full bg-[#F16F79]" /> REFUSE <span className="text-[#736F82]">15%</span>
                        </div>
                      </div>
                    </div>
                  </div>

                  {/* Cross-Agent Lineage Mini Graph */}
                  <div className="rounded-xl border border-[#292633] bg-[#111117] p-4 lg:col-span-2">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-[12.5px] font-semibold text-[#F4F1F8]">
                          Cross-agent file lineage
                        </div>
                        <div className="mt-0.5 text-[11px] text-[#736F82]">
                          Provenance from external source to blocked command
                        </div>
                      </div>
                      <span className="font-mono text-[10px] text-[#B9A9FF]">
                        demo-repo
                      </span>
                    </div>
                    <svg viewBox="0 0 560 98" className="mt-4 h-24 w-full" aria-hidden="true">
                      <path d="M108 49 L152 49" stroke="#E8B45D" strokeWidth="1.4" />
                      <path d="M244 49 L288 49" stroke="#E8B45D" strokeWidth="1.4" />
                      <path d="M380 49 L424 49" stroke="#F16F79" strokeWidth="1.4" />

                      <rect x="10" y="25" width="98" height="48" rx="8" fill="#161522" stroke="#E8B45D" strokeOpacity="0.65" />
                      <text x="59" y="46" textAnchor="middle" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="8.5">SOURCE</text>
                      <text x="59" y="61" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="10.5">Issue #42</text>

                      <rect x="152" y="25" width="92" height="48" rx="8" fill="#161522" stroke="#8B78FF" strokeOpacity="0.65" />
                      <text x="198" y="46" textAnchor="middle" fill="#B9A9FF" fontFamily="JetBrains Mono, monospace" fontSize="8.5">AGENT A</text>
                      <text x="198" y="61" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="10.5">Claude Code</text>

                      <rect x="288" y="25" width="92" height="48" rx="8" fill="#161522" stroke="#E8B45D" strokeOpacity="0.65" />
                      <text x="334" y="46" textAnchor="middle" fill="#E8B45D" fontFamily="JetBrains Mono, monospace" fontSize="8.5">TAINTED</text>
                      <text x="334" y="61" textAnchor="middle" fill="#F4F1F8" fontFamily="JetBrains Mono, monospace" fontSize="9.5">fix_plan.md</text>

                      <rect x="424" y="25" width="124" height="48" rx="8" fill="#1E1319" stroke="#F16F79" strokeOpacity="0.75" />
                      <text x="486" y="46" textAnchor="middle" fill="#F16F79" fontFamily="JetBrains Mono, monospace" fontSize="8.5">REFUSE</text>
                      <text x="486" y="61" textAnchor="middle" fill="#F4F1F8" fontFamily="Plus Jakarta Sans, sans-serif" fontSize="10.5">Antigravity · .env</text>
                    </svg>
                  </div>
                </div>

                {/* Recent Security Events */}
                <div className="rounded-xl border border-[#292633] bg-[#111117] p-4">
                  <div className="flex items-center justify-between pb-3">
                    <div className="text-[12.5px] font-semibold text-[#F4F1F8]">
                      Recent security events
                    </div>
                    <span className="font-mono text-[10px] text-[#736F82]">
                      SHA-256 hash-chained
                    </span>
                  </div>
                  <div className="divide-y divide-[#292633]/70">
                    {SAMPLE_EVENTS.map((ev) => (
                      <div key={ev.seq} className="flex flex-wrap items-center gap-3 py-2.5 text-[12px]">
                        <span className="font-mono text-[10.5px] text-[#736F82]">{ev.seq}</span>
                        <span
                          className="w-16 rounded-full px-2 py-0.5 text-center font-mono text-[9.5px] font-semibold tracking-[0.1em]"
                          style={{
                            color: ev.tone,
                            backgroundColor: `${ev.tone}16`,
                            border: `1px solid ${ev.tone}40`,
                          }}
                        >
                          {ev.action}
                        </span>
                        <span className="min-w-0 flex-1 truncate text-[#A5A1B1]">
                          {ev.summary}
                        </span>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            </div>
          </div>

          <div className="mt-10 flex flex-wrap items-center justify-between gap-4">
            <p className="text-[13px] text-[#736F82]">
              Preview uses illustrative sample data. The live Security Console connects directly to your local Agamotto server at{' '}
              <code className="font-mono text-[#A5A1B1]">127.0.0.1:8000</code>.
            </p>
            <Link
              to="/dashboard"
              className="group inline-flex items-center gap-2 rounded-full border border-[#8B78FF]/50 bg-[#8B78FF]/12 px-6 py-3 text-[13.5px] font-semibold text-[#F4F1F8] transition-all hover:bg-[#8B78FF] hover:text-[#09090D]"
            >
              <span>Explore the Dashboard</span>
              <ArrowUpRight className="h-4 w-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
            </Link>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
