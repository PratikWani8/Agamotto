import { Link } from 'react-router-dom';
import { ArrowUpRight, Github } from 'lucide-react';
import { AgamottoMark } from './AgamottoMark';
import { CLIENT_DOCS_URL, DOCS_URL, REPO_URL, SERVER_BRANCH_URL } from './constants';

export function Footer() {
  const scrollTo = (id: string) => {
    const el = document.getElementById(id);
    if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' });
  };

  return (
    <footer className="relative z-10 border-t border-[#292633] bg-transparent py-16">
      <div className="mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-12 lg:grid-cols-12">
          <div className="lg:col-span-5">
            <div className="flex items-center gap-2.5">
              <AgamottoMark size={26} />
              <span className="text-[13px] font-bold tracking-[0.22em] text-[#F4F1F8]">
                AGAMOTTO
              </span>
            </div>
            <p className="mt-4 max-w-[360px] text-[13.5px] leading-[1.65] text-[#A5A1B1]">
              Universal security verification layer for AI coding agents.
              Deterministic policy enforcement powered by cross-agent file
              lineage and tamper-evident audit logging.
            </p>
          </div>

          <div className="grid grid-cols-2 gap-8 sm:grid-cols-3 lg:col-span-7">
            <div>
              <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#736F82]">
                Product
              </div>
              <ul className="mt-4 space-y-2.5 text-[13px] text-[#A5A1B1]">
                <li>
                  <button type="button" onClick={() => scrollTo('product')} className="hover:text-[#F4F1F8] transition-colors">
                    The Problem
                  </button>
                </li>
                <li>
                  <button type="button" onClick={() => scrollTo('how-it-works')} className="hover:text-[#F4F1F8] transition-colors">
                    How It Works
                  </button>
                </li>
                <li>
                  <button type="button" onClick={() => scrollTo('security')} className="hover:text-[#F4F1F8] transition-colors">
                    Security Architecture
                  </button>
                </li>
                <li>
                  <button type="button" onClick={() => scrollTo('integrations')} className="hover:text-[#F4F1F8] transition-colors">
                    Integrations
                  </button>
                </li>
                <li>
                  <Link to="/dashboard" className="hover:text-[#F4F1F8] transition-colors">
                    Security Console
                  </Link>
                </li>
              </ul>
            </div>

            <div>
              <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#736F82]">
                Documentation
              </div>
              <ul className="mt-4 space-y-2.5 text-[13px] text-[#A5A1B1]">
                <li>
                  <a href={DOCS_URL} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 hover:text-[#F4F1F8] transition-colors">
                    Overview <ArrowUpRight className="h-3 w-3 opacity-60" />
                  </a>
                </li>
                <li>
                  <a href={CLIENT_DOCS_URL} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 hover:text-[#F4F1F8] transition-colors">
                    Frontend Console <ArrowUpRight className="h-3 w-3 opacity-60" />
                  </a>
                </li>
                <li>
                  <a href={SERVER_BRANCH_URL} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 hover:text-[#F4F1F8] transition-colors">
                    Rust Engine <ArrowUpRight className="h-3 w-3 opacity-60" />
                  </a>
                </li>
              </ul>
            </div>

            <div>
              <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#736F82]">
                Source
              </div>
              <ul className="mt-4 space-y-2.5 text-[13px] text-[#A5A1B1]">
                <li>
                  <a
                    href={REPO_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-2 hover:text-[#F4F1F8] transition-colors"
                  >
                    <Github className="h-3.5 w-3.5" />
                    <span>GitHub Repository</span>
                  </a>
                </li>
              </ul>
            </div>
          </div>
        </div>

        <div className="mt-14 flex flex-col items-start justify-between gap-3 border-t border-[#292633] pt-7 text-[12px] text-[#736F82] sm:flex-row sm:items-center">
          <div>© {new Date().getFullYear()} Agamotto. All rights reserved.</div>
          <div className="font-mono text-[11px] tracking-[0.08em]">
            Risk = Taint × Blast Radius
          </div>
        </div>
      </div>
    </footer>
  );
}
