import { Link } from 'react-router-dom';
import { ArrowLeft } from 'lucide-react';
import { AgamottoLogo } from '@/components/AgamottoLogo';
import { Card } from '@/components/ui/card';

export function AuthShell({
  title,
  description,
  backTo = '/',
  backLabel = 'Back to home',
  children,
}: {
  title: string;
  description: string;
  backTo?: string;
  backLabel?: string;
  children: React.ReactNode;
}) {
  return (
    <div className="flex min-h-screen w-full flex-col items-center justify-center bg-background px-4 py-12">
      <div className="mb-4 w-full max-w-[440px]">
        <Link
          to={backTo}
          className="inline-flex items-center gap-1.5 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground focus:outline-none"
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          <span>{backLabel}</span>
        </Link>
      </div>
      <div className="mb-6">
        <Link to="/" className="inline-flex focus:outline-none">
          <AgamottoLogo />
        </Link>
      </div>
      <Card className="w-full max-w-[440px] border-border bg-card p-6 shadow-elevated sm:p-8">
        <div className="mb-6 space-y-1.5">
          <h1 className="text-xl font-bold tracking-tight text-foreground">{title}</h1>
          <p className="text-xs leading-relaxed text-muted-foreground">{description}</p>
        </div>
        {children}
      </Card>
      <p className="mt-6 text-center text-[11px] text-muted-foreground">
        Local-first security console · Sessions stored via HttpOnly cookies
      </p>
    </div>
  );
}
