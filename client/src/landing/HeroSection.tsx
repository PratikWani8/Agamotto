import { Link } from 'react-router-dom';
import { motion } from 'framer-motion';
import { ArrowDown, ArrowUpRight } from 'lucide-react';
import { SecurityNetworkVisual } from './SecurityNetworkVisual';
import { EASE_EDITORIAL } from './motion';

export function HeroSection() {
  const scrollToArchitecture = () => {
    const el = document.getElementById('security');
    if (el) el.scrollIntoView({ behavior: 'smooth', block: 'start' });
  };

  return (
    <section
      id="top"
      className="relative flex min-h-[100svh] items-center pt-28 pb-16 sm:pt-32 lg:pb-24"
    >
      <div className="relative z-10 mx-auto w-full max-w-[1440px] px-5 sm:px-8 lg:px-12">
        <div className="grid items-center gap-12 lg:grid-cols-12 lg:gap-10">
          {/* Editorial copy */}
          <div className="lg:col-span-6">

            <motion.h1
              initial={{ opacity: 0, y: 24 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.78, delay: 0.08, ease: EASE_EDITORIAL }}
              className="text-[clamp(2.65rem,5.4vw,4.85rem)] font-bold leading-[1.03] tracking-[-0.035em] text-[#F4F1F8]"
            >
              Your AI agents need a security layer.
            </motion.h1>

            <motion.p
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.78, delay: 0.16, ease: EASE_EDITORIAL }}
              className="font-serif-display mt-3 text-[clamp(2.4rem,4.6vw,4.1rem)] italic leading-[1.05] tracking-[-0.01em] text-[#B9A9FF]"
            >
              Meet Agamotto.
            </motion.p>

            <motion.p
              initial={{ opacity: 0, y: 18 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.78, delay: 0.24, ease: EASE_EDITORIAL }}
              className="mt-7 max-w-[540px] text-[15.5px] leading-[1.68] text-[#A5A1B1] sm:text-[17px]"
            >
              An independent security verification layer that evaluates AI coding
              agent actions, tracks untrusted information across files and agents,
              and prevents dangerous operations before they execute.
            </motion.p>

            <motion.div
              initial={{ opacity: 0, y: 16 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.78, delay: 0.32, ease: EASE_EDITORIAL }}
              className="mt-9 flex flex-wrap items-center gap-4"
            >
              <Link
                to="/dashboard"
                className="group inline-flex items-center gap-2 rounded-full bg-[#F4F1F8] px-6 py-3.5 text-[13.5px] font-semibold text-[#09090D] transition-all hover:bg-[#B9A9FF]"
              >
                <span>Explore Agamotto</span>
                <ArrowUpRight className="h-4 w-4 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
              </Link>
              <button
                type="button"
                onClick={scrollToArchitecture}
                className="group inline-flex items-center gap-2 rounded-full border border-[#292633] bg-transparent px-6 py-3.5 text-[13.5px] font-medium text-[#F4F1F8] transition-colors hover:border-[#8B78FF]/70 hover:bg-[#111117]"
              >
                <span>Understand the Architecture</span>
                <ArrowDown className="h-3.5 w-3.5 text-[#A5A1B1] transition-transform group-hover:translate-y-0.5" />
              </button>
            </motion.div>

            {/* Restrained core principle line */}
            <motion.div
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              transition={{ duration: 0.9, delay: 0.45 }}
              className="mt-12 flex flex-wrap items-center gap-x-6 gap-y-2 border-t border-[#292633]/80 pt-6 font-mono text-[11px] uppercase tracking-[0.16em] text-[#736F82]"
            >
              <span>
                Core principle:{' '}
                <strong className="font-medium text-[#F4F1F8]">
                  Risk = Taint × Blast Radius
                </strong>
              </span>
              <span className="hidden h-3 w-px bg-[#292633] sm:inline-block" aria-hidden="true" />
              <span>Zero LLM policy judgments</span>
            </motion.div>
          </div>

          {/* Animated security telemetry visual */}
          <motion.div
            initial={{ opacity: 0, y: 26, scale: 0.985 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            transition={{ duration: 0.85, delay: 0.2, ease: EASE_EDITORIAL }}
            className="lg:col-span-6"
          >
            <SecurityNetworkVisual />
          </motion.div>
        </div>
      </div>
    </section>
  );
}
