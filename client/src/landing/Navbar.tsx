import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { AnimatePresence, motion, useScroll, useSpring } from 'framer-motion';
import { ArrowUpRight, Github, Menu, X } from 'lucide-react';
import { AgamottoMark } from './AgamottoMark';
import { LANDING_NAV_ITEMS, REPO_URL } from './constants';
import { EASE_EDITORIAL } from './motion';

export function Navbar() {
  const [scrolled, setScrolled] = useState(false);
  const [activeSection, setActiveSection] = useState<string>('');
  const [mobileOpen, setMobileOpen] = useState(false);

  const { scrollYProgress } = useScroll();
  const scaleX = useSpring(scrollYProgress, {
    stiffness: 180,
    damping: 30,
    restDelta: 0.001,
  });

  useEffect(() => {
    const ids = ['product', 'how-it-works', 'security', 'integrations'];

    const updateActive = () => {
      setScrolled(window.scrollY > 28);
      const triggerY = window.innerHeight * 0.35;
      let current = '';

      for (const id of ids) {
        const el = document.getElementById(id);
        if (!el) continue;
        const rect = el.getBoundingClientRect();
        if (rect.top <= triggerY && rect.bottom > 120) {
          current = id;
        }
      }

      if (window.scrollY < 260) {
        current = '';
      }

      setActiveSection(current);
    };

    updateActive();
    window.addEventListener('scroll', updateActive, { passive: true });
    window.addEventListener('resize', updateActive, { passive: true });
    return () => {
      window.removeEventListener('scroll', updateActive);
      window.removeEventListener('resize', updateActive);
    };
  }, []);

  const scrollToSection = (id: string) => {
    setMobileOpen(false);
    setActiveSection(id);
    const el = document.getElementById(id);
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  };

  return (
    <header
      className={`fixed inset-x-0 top-0 z-50 transition-all duration-300 ${
        scrolled
          ? 'border-b border-[#292633]/90 bg-[#09090D]/82 backdrop-blur-xl'
          : 'border-b border-transparent bg-transparent'
      }`}
    >
      <div className="relative mx-auto flex h-[72px] max-w-[1440px] items-center justify-between px-5 sm:px-8 lg:px-12">
        {/* Brand */}
        <a
          href="#top"
          onClick={(e) => {
            e.preventDefault();
            window.scrollTo({ top: 0, behavior: 'smooth' });
          }}
          className="flex items-center gap-2.5 focus:outline-none focus-visible:ring-1 focus-visible:ring-[#8B78FF] rounded-md"
          aria-label="Agamotto Home"
        >
          <AgamottoMark size={28} />
          <span className="text-[13px] font-bold tracking-[0.22em] text-[#F4F1F8]">
            AGAMOTTO
          </span>
        </a>

        {/* Desktop navigation */}
        <nav aria-label="Primary" className="hidden items-center gap-8 lg:flex">
          {LANDING_NAV_ITEMS.map((item) => {
            if ('external' in item && item.external) {
              return (
                <a
                  key={item.id}
                  href={item.href}
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-1 text-[12.5px] font-medium text-[#A5A1B1] transition-colors hover:text-[#F4F1F8]"
                >
                  {item.label}
                  <ArrowUpRight className="h-3 w-3 opacity-60" />
                </a>
              );
            }
            const isActive = activeSection === item.id;
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => scrollToSection(item.id)}
                className={`relative py-1 text-[12.5px] font-medium transition-colors ${
                  isActive ? 'text-[#F4F1F8]' : 'text-[#A5A1B1] hover:text-[#F4F1F8]'
                }`}
              >
                {item.label}
                {isActive && (
                  <motion.span
                    layoutId="nav-active-underline"
                    transition={{ duration: 0.32, ease: EASE_EDITORIAL }}
                    className="absolute inset-x-0 -bottom-1.5 h-[1.5px] rounded-full bg-[#8B78FF]"
                  />
                )}
              </button>
            );
          })}
        </nav>

        {/* Right CTA */}
        <div className="hidden items-center gap-3 lg:flex">
          <a
            href={REPO_URL}
            target="_blank"
            rel="noreferrer"
            aria-label="Agamotto on GitHub"
            className="inline-flex h-9 w-9 items-center justify-center rounded-full border border-[#292633] bg-[#111117]/80 text-[#A5A1B1] transition-all hover:border-[#8B78FF]/60 hover:bg-[#8B78FF]/10 hover:text-[#F4F1F8]"
          >
            <Github className="h-4 w-4" />
          </a>
          <Link
            to="/dashboard"
            className="group inline-flex items-center gap-2 rounded-full border border-[#292633] bg-[#111117]/80 px-4 py-2 text-[12.5px] font-medium text-[#F4F1F8] transition-all hover:border-[#8B78FF]/60 hover:bg-[#8B78FF]/10"
          >
            <span>Explore Dashboard</span>
            <ArrowUpRight className="h-3.5 w-3.5 text-[#B9A9FF] transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5" />
          </Link>
        </div>

        {/* Mobile menu button */}
        <button
          type="button"
          onClick={() => setMobileOpen((v) => !v)}
          className="inline-flex h-10 w-10 items-center justify-center rounded-full border border-[#292633] text-[#F4F1F8] lg:hidden"
          aria-label={mobileOpen ? 'Close menu' : 'Open menu'}
          aria-expanded={mobileOpen}
        >
          {mobileOpen ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
        </button>
      </div>

      {/* Edge-to-edge hairline scroll progress */}
      <motion.div
        style={{ scaleX, transformOrigin: '0% 50%' }}
        className="pointer-events-none absolute inset-x-0 bottom-0 h-[1px] bg-gradient-to-r from-[#8B78FF]/40 via-[#B9A9FF] to-[#48C99A]/60"
      />

      {/* Mobile drawer */}
      <AnimatePresence>
        {mobileOpen && (
          <motion.div
            initial={{ opacity: 0, y: -12 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -12 }}
            transition={{ duration: 0.25, ease: EASE_EDITORIAL }}
            className="border-b border-[#292633] bg-[#09090D]/96 px-6 pb-6 pt-4 backdrop-blur-2xl lg:hidden"
          >
            <div className="flex flex-col divide-y divide-[#292633]/70">
              {LANDING_NAV_ITEMS.map((item) => {
                if ('external' in item && item.external) {
                  return (
                    <a
                      key={item.id}
                      href={item.href}
                      target="_blank"
                      rel="noreferrer"
                      onClick={() => setMobileOpen(false)}
                      className="flex items-center justify-between py-3.5 text-sm font-medium text-[#A5A1B1]"
                    >
                      <span>{item.label}</span>
                      <ArrowUpRight className="h-4 w-4" />
                    </a>
                  );
                }
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => scrollToSection(item.id)}
                    className="flex items-center justify-between py-3.5 text-left text-sm font-medium text-[#F4F1F8]"
                  >
                    <span>{item.label}</span>
                    {activeSection === item.id && (
                      <span className="h-1.5 w-1.5 rounded-full bg-[#8B78FF]" />
                    )}
                  </button>
                );
              })}
            </div>
            <Link
              to="/dashboard"
              onClick={() => setMobileOpen(false)}
              className="mt-5 flex w-full items-center justify-center gap-2 rounded-full bg-[#8B78FF] px-5 py-3 text-sm font-semibold text-[#09090D]"
            >
              <span>Explore Dashboard</span>
              <ArrowUpRight className="h-4 w-4" />
            </Link>
          </motion.div>
        )}
      </AnimatePresence>
    </header>
  );
}
