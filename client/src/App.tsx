import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { Toaster } from 'sonner';
import { TooltipProvider } from '@/components/ui/interactive';
import { ErrorBoundary } from '@/components/ErrorBoundary';
import { SettingsProvider } from '@/hooks/SettingsContext';
import { RealtimeProvider } from '@/hooks/RealtimeContext';
import { AppLayout } from '@/layouts/AppLayout';
import { LandingPage } from '@/landing/LandingPage';
import { DashboardPage } from '@/pages/DashboardPage';
import { LiveMonitoringPage } from '@/pages/LiveMonitoringPage';
import { AgentsPage } from '@/pages/AgentsPage';
import { SessionsPage } from '@/pages/SessionsPage';
import { LineagePage } from '@/pages/LineagePage';
import { DecisionsPage } from '@/pages/DecisionsPage';
import { ApprovalsPage } from '@/pages/ApprovalsPage';
import { SourcesPage } from '@/pages/SourcesPage';
import { PoliciesPage } from '@/pages/PoliciesPage';
import { AuditLogsPage } from '@/pages/AuditLogsPage';
import { IntegrationsPage } from '@/pages/IntegrationsPage';
import { SettingsPage } from '@/pages/SettingsPage';

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 10000,
      refetchOnWindowFocus: false,
      retry: 1,
    },
  },
});

export default function App() {
  return (
    <ErrorBoundary>
      <QueryClientProvider client={queryClient}>
        <SettingsProvider>
          <RealtimeProvider>
            <TooltipProvider>
              <BrowserRouter>
                <Routes>
                  <Route path="/" element={<LandingPage />} />
                  <Route element={<AppLayout />}>
                    <Route path="/dashboard" element={<DashboardPage />} />
                    <Route path="/monitoring" element={<LiveMonitoringPage />} />
                    <Route path="/agents" element={<AgentsPage />} />
                    <Route path="/sessions" element={<SessionsPage />} />
                    <Route path="/lineage" element={<LineagePage />} />
                    <Route path="/decisions" element={<DecisionsPage />} />
                    <Route path="/approvals" element={<ApprovalsPage />} />
                    <Route path="/sources" element={<SourcesPage />} />
                    <Route path="/policies" element={<PoliciesPage />} />
                    <Route path="/audit" element={<AuditLogsPage />} />
                    <Route path="/integrations" element={<IntegrationsPage />} />
                    <Route path="/settings" element={<SettingsPage />} />
                    <Route path="*" element={<Navigate to="/dashboard" replace />} />
                  </Route>
                </Routes>
              </BrowserRouter>
              <Toaster position="bottom-right" richColors closeButton />
            </TooltipProvider>
          </RealtimeProvider>
        </SettingsProvider>
      </QueryClientProvider>
    </ErrorBoundary>
  );
}
