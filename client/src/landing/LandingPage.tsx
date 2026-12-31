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

  const handleAeroError = useCallback((error: Error) => {
    console.warn('[AeroShards] WebGPU unavailable, using static backdrop:', error.message);
    setWebgpuFailed(true);
  }, []);

  useEffect(() => {
    document.documentElement.classList.add('ag-landing-scroll');
    document.title = 'Agamotto — Security Verification Layer for AI Coding Agents';
    return () => {
      document.documentElement.classList.remove('ag-landing-scroll');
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
