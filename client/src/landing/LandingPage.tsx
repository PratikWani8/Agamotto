import { useCallback, useEffect, useState } from 'react';
import { MotionConfig } from 'framer-motion';
import AeroShards from './AeroShards';
import { AeroShardsFallback } from './AeroShardsFallback';
import { Navbar } from './Navbar';
import { HeroSection } from './HeroSection';
import { ProblemSection } from './ProblemSection';
import { DecisionSection } from './DecisionSection';
import { FileLineageSection } from './FileLineageSection';
import { WorkflowSection } from './WorkflowSection';
import { ArchitectureSection } from './ArchitectureSection';
import { IntegrationsSection } from './IntegrationsSection';
import { DashboardPreview } from './DashboardPreview';
import { FinalCTA } from './FinalCTA';
import { Footer } from './Footer';
import './landing.css';

export function LandingPage() {
  const [webgpuFailed, setWebgpuFailed] = useState(false);
  const [pastHero, setPastHero] = useState(false);

  const handleAeroError = useCallback((error: Error) => {
    console.warn('[AeroShards] WebGPU unavailable, using static backdrop:', error.message);
    setWebgpuFailed(true);
  }, []);

  useEffect(() => {
    document.documentElement.classList.add('ag-landing-scroll');
    document.title = 'Agamotto — Security Verification Layer for AI Coding Agents';

    const onScroll = () => {
      const hero = document.getElementById('top');
      const threshold = hero ? hero.offsetHeight * 0.65 : window.innerHeight * 0.65;
      setPastHero(window.scrollY > threshold);
    };

    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    window.addEventListener('resize', onScroll, { passive: true });
    return () => {
      document.documentElement.classList.remove('ag-landing-scroll');
      window.removeEventListener('scroll', onScroll);
      window.removeEventListener('resize', onScroll);
    };
  }, []);

  return (
    <MotionConfig reducedMotion="user">
      <div className="ag-landing">
        {/* Interactive AeroShards layer spanning the full viewport (WebGPU primary, Canvas 2D fallback) */}
        <div aria-hidden="true" className="fixed inset-0 z-0 pointer-events-none">
          {!webgpuFailed ? (
            <AeroShards
              shardColor="#896ABD"
              accentColor="#A855F7"
              backgroundColor="transparent"
              placement="full"
              material="glass"
              markers="plus"
              count={1300}
              depthOfField={0.75}
              vignette={0.3}
              mouseInteraction
              pulseOnClick
              holdToGather
              onError={handleAeroError}
            />
          ) : (
            <AeroShardsFallback
              shardColor="#896ABD"
              accentColor="#A855F7"
              markers="plus"
              count={520}
              mouseInteraction
              pulseOnClick
              holdToGather
            />
          )}
        </div>

        {/* Smooth backdrop blur overlay activated after scrolling past the hero section */}
        <div
          aria-hidden="true"
          className={`fixed inset-0 z-[1] pointer-events-none transition-all duration-500 ease-out ${
            pastHero
              ? 'bg-[#09090D]/30 backdrop-blur-[3px] opacity-100'
              : 'bg-[#09090D]/0 backdrop-blur-0 opacity-0'
          }`}
        />

        <Navbar />

        <main className="relative z-10">
          <HeroSection />
          <ProblemSection />
          <DecisionSection />
          <FileLineageSection />
          <WorkflowSection />
          <ArchitectureSection />
          <IntegrationsSection />
          <DashboardPreview />
          <FinalCTA />
        </main>

        <Footer />
      </div>
    </MotionConfig>
  );
}
