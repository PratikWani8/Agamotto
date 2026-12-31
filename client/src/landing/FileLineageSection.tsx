import { LineageVisualization } from './LineageVisualization';
import { Eyebrow, Reveal } from './motion';

export function FileLineageSection() {
  return (
    <section className="relative py-24 sm:py-32">
      <div className="ag-editorial-rule absolute inset-x-0 top-0" aria-hidden="true" />

      <div className="relative z-10 mx-auto max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid gap-8 lg:grid-cols-12 lg:items-end">
          <Reveal className="lg:col-span-8">
            <Eyebrow index="03" label="Signature Capability · Cross-Agent File Lineage" />
            <h2 className="mt-6 text-[clamp(2.2rem,4.7vw,4.15rem)] font-bold leading-[1.03] tracking-[-0.035em] text-[#F4F1F8]">
              Trust doesn&apos;t travel with a filename.{' '}
              <span className="font-serif-display font-normal italic text-[#F16F79]">
                Risk does.
              </span>
            </h2>
          </Reveal>
          <Reveal delay={0.1} className="lg:col-span-4 lg:pb-2">
            <p className="text-[15px] leading-[1.68] text-[#A5A1B1]">
              Agamotto tracks the origin and propagation of untrusted information
              through files and across multiple AI agents—even when one agent
              hands context to another through{' '}
              <code className="rounded bg-[#1B1926] px-1.5 py-0.5 font-mono text-[13px] text-[#B9A9FF]">
                fix_plan.md
              </code>
              .
            </p>
          </Reveal>
        </div>

        <Reveal delay={0.14} className="mt-14">
          <LineageVisualization />
        </Reveal>

        {/* Monotonic invariants note */}
        <Reveal delay={0.18} className="mt-8 grid gap-6 border-t border-[#292633] pt-7 sm:grid-cols-3">
          <div>
            <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#B9A9FF]">
              Sticky provenance
            </div>
            <p className="mt-1.5 text-[13.5px] leading-[1.6] text-[#A5A1B1]">
              Repeated edits increment file revisions without laundering or
              discarding upstream source IDs.
            </p>
          </div>
          <div>
            <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#B9A9FF]">
              Rename &amp; delete safe
            </div>
            <p className="mt-1.5 text-[13.5px] leading-[1.6] text-[#A5A1B1]">
              Renames transfer full taint history to the destination path.
              Deletes tombstone records so lineage graphs stay intact.
            </p>
          </div>
          <div>
            <div className="font-mono text-[10.5px] uppercase tracking-[0.16em] text-[#B9A9FF]">
              Workspace-scoped paths
            </div>
            <p className="mt-1.5 text-[13.5px] leading-[1.6] text-[#A5A1B1]">
              Paths are normalized relative to validated workspace roots,
              rejecting traversal and symlink escapes.
            </p>
          </div>
        </Reveal>
      </div>
    </section>
  );
}
