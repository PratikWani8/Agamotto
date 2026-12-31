import { Link } from 'react-router-dom';
import { ArrowUpRight, BookOpen } from 'lucide-react';
import { DOCS_URL } from './constants';
import { Reveal } from './motion';

export function FinalCTA() {
  return (
    <section className="relative overflow-hidden py-28 sm:py-36">
      <div className="ag-editorial-rule absolute inset-x-0 top-0" aria-hidden="true" />

      <div className="relative z-10 mx-auto max-w-[1040px] px-5 text-center sm:px-8">
        <Reveal>
          <div className="font-mono text-[11px] uppercase tracking-[0.22em] text-[#8B78FF]">
            ACT · ASK · REFUSE
          </div>
          <h2 className="mt-6 text-[clamp(2.4rem,5.6vw,4.8rem)] font-bold leading-[1.03] tracking-[-0.035em] text-[#F4F1F8]">
            Let your agents build.{' '}
            <span className="font-serif-display block font-normal italic text-[#B9A9FF] sm:inline">
              Let Agamotto verify.
            </span>
          </h2>
          <p className="mx-auto mt-7 max-w-[600px] text-[16px] leading-[1.7] text-[#A5A1B1]">
            Give AI coding agents the freedom to work, with a security layer
            that understands where information came from and what an action
            could affect.
          </p>

          <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
            <Link
              to="/dashboard"
              className="group inline-flex items-center gap-2 rounded-full bg-[#F4F1F8] px-7 py-3.5 text-[14px] font-semibold text-[#09090D] transition-all hover:bg-[#B9A9FF]"
            >
              <span>Explore Agamotto</span>
              <ArrowUpRight className="h-4 w-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
            </Link>
            <a
              href={DOCS_URL}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-2 rounded-full border border-[#292633] bg-[#111117]/70 px-7 py-3.5 text-[14px] font-medium text-[#F4F1F8] transition-colors hover:border-[#8B78FF]/70"
            >
              <BookOpen className="h-4 w-4 text-[#A5A1B1]" />
              <span>View Documentation</span>
            </a>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
