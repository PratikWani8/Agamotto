import { Link } from 'react-router-dom';
import { ArrowUpRight } from 'lucide-react';
import { Eyebrow, Reveal } from './motion';

interface IntegrationItem {
  name: string;
  vendor: string;
  status: 'Available' | 'Planned' | 'Coming Soon';
  mechanism: string;
  notes: string;
}

const INTEGRATIONS: IntegrationItem[] = [
  {
    name: 'Claude Code',
    vendor: 'Anthropic',
    status: 'Available',
    mechanism: 'settings.json PreToolUse / PostToolUse hook adapter',
    notes:
      'Implemented on the server branch via POST /api/v1/hooks/claude-code and the local agamotto-hook CLI bridge (exit code 2 + deny on REFUSE).',
  },
  {
    name: 'Google Antigravity',
    vendor: 'Google',
    status: 'Available',
    mechanism: '.agents/hooks.json camelCase PreToolUse adapter',
    notes:
      'Implemented via POST /api/v1/hooks/antigravity. Emits exit 0 with explicit JSON decision ("allow" | "ask" | "deny") per Antigravity hook contract.',
  },
  {
    name: 'OpenAI Codex',
    vendor: 'OpenAI',
    status: 'Coming Soon',
    mechanism: 'Adapter interface planned on shared PreOperationEvent schema',
    notes:
      'Not yet implemented in this repository. Will reuse the same deterministic policy engine and cross-agent lineage store.',
  },
];

export function IntegrationsSection() {
  return (
    <section id="integrations" className="relative py-24 sm:py-32">
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-8 lg:grid-cols-12 lg:items-end">
          <Reveal className="lg:col-span-8">
            <Eyebrow index="06" label="Supported Integrations" />
            <h2 className="mt-6 text-[clamp(2rem,4.1vw,3.6rem)] font-bold leading-[1.06] tracking-[-0.03em] text-[#F4F1F8]">
              One security layer.{' '}
              <span className="font-serif-display font-normal italic text-[#B9A9FF]">
                Multiple AI coding environments.
              </span>
            </h2>
          </Reveal>
          <Reveal delay={0.08} className="lg:col-span-4 lg:pb-1 lg:text-right">
            <Link
              to="/integrations"
              className="group inline-flex items-center gap-1.5 text-[13.5px] font-medium text-[#B9A9FF] transition-colors hover:text-[#F4F1F8]"
            >
              <span>Inspect integration setup</span>
              <ArrowUpRight className="h-4 w-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
            </Link>
          </Reveal>
        </div>

        <div className="mt-14 divide-y divide-[#292633] border-y border-[#292633]">
          {INTEGRATIONS.map((item, idx) => {
            const isAvailable = item.status === 'Available';
            return (
              <Reveal
                key={item.name}
                delay={idx * 0.08}
                className="grid items-start gap-6 py-9 transition-colors hover:bg-[#111117]/40 sm:px-4 lg:grid-cols-12 lg:items-center"
              >
                <div className="lg:col-span-4">
                  <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#736F82]">
                    {item.vendor}
                  </div>
                  <div className="mt-1 text-[clamp(1.6rem,2.4vw,2.1rem)] font-bold tracking-[-0.025em] text-[#F4F1F8]">
                    {item.name}
                  </div>
                </div>

                <div className="lg:col-span-6">
                  <div className="font-mono text-[12px] text-[#B9A9FF]">
                    {item.mechanism}
                  </div>
                  <p className="mt-2 text-[14px] leading-[1.6] text-[#A5A1B1]">
                    {item.notes}
                  </p>
                </div>

                <div className="lg:col-span-2 lg:flex lg:justify-end">
                  <span
                    className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 font-mono text-[10.5px] font-semibold uppercase tracking-[0.12em] ${
                      isAvailable
                        ? 'border-[#48C99A]/35 bg-[#48C99A]/10 text-[#48C99A]'
                        : 'border-[#292633] bg-[#14131C] text-[#A5A1B1]'
                    }`}
                  >
                    <span
                      className={`h-1.5 w-1.5 rounded-full ${
                        isAvailable ? 'bg-[#48C99A]' : 'bg-[#736F82]'
                      }`}
                    />
                    {item.status}
                  </span>
                </div>
              </Reveal>
            );
          })}
        </div>

        <p className="mt-6 text-[12.5px] text-[#736F82]">
          Statuses reflect current repository implementation. Hook-based
          integrations require local setup in each agent CLI and report
          connection state live inside the console—never simulated.
        </p>
      </div>
    </section>
  );
}
