import React from 'react';
import { AlertCircle, Inbox, RefreshCw, ServerOff } from 'lucide-react';
import { ApiClientError } from '@/services/api';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/controls';
import { cn } from '@/lib/utils';

export function PageHeader({
  title,
  description,
  actions,
}: {
  title: string;
  description: string;
  actions?: React.ReactNode;
}) {
  return (
    <div className="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
      <div className="space-y-1">
        <h1 className="text-xl font-semibold tracking-tight text-foreground sm:text-2xl">
          {title}
        </h1>
        <p className="text-sm text-muted-foreground">{description}</p>
      </div>
      {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
    </div>
  );
}

export function LoadingCards({ count = 4 }: { count?: number }) {
  return (
    <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      {Array.from({ length: count }).map((_, idx) => (
        <Card key={idx} className="p-5 space-y-3">
          <Skeleton className="h-3.5 w-24" />
          <Skeleton className="h-8 w-16" />
          <Skeleton className="h-3 w-32" />
        </Card>
      ))}
    </div>
  );
}

export function LoadingTable({ rows = 6 }: { rows?: number }) {
  return (
    <Card className="p-5 space-y-3">
      <Skeleton className="h-8 w-full" />
      {Array.from({ length: rows }).map((_, idx) => (
        <Skeleton key={idx} className="h-11 w-full" />
      ))}
    </Card>
  );
}

export function ErrorState({
  error,
  onRetry,
  title,
  className,
}: {
  error: unknown;
  onRetry?: () => void;
  title?: string;
  className?: string;
}) {
  const apiErr = error instanceof ApiClientError ? error : null;
  const isUnreachable = Boolean(apiErr?.isNetworkError || apiErr?.isUnavailable);
  const message =
    error instanceof Error
      ? error.message
      : 'Unable to load data from the Agamotto backend.';

  return (
    <Card
      className={cn(
        'flex flex-col items-center justify-center gap-3 p-10 text-center',
        className
      )}
    >
      <div
        className={cn(
          'flex h-11 w-11 items-center justify-center rounded-xl',
          isUnreachable ? 'bg-[#D99A38]/12 text-[#B87D1D]' : 'bg-[#D9535D]/12 text-[#D9535D]'
        )}
      >
        {isUnreachable ? <ServerOff className="h-5 w-5" /> : <AlertCircle className="h-5 w-5" />}
      </div>
      <div className="space-y-1 max-w-md">
        <h3 className="text-sm font-semibold text-foreground">
          {title ?? (isUnreachable ? 'Backend server unreachable' : 'Failed to load data')}
        </h3>
        <p className="text-xs text-muted-foreground leading-relaxed">{message}</p>
        {apiErr?.code && (
          <p className="font-mono text-[11px] text-muted-foreground/80 pt-1">
            Error code: {apiErr.code}
            {apiErr.status ? ` (HTTP ${apiErr.status})` : ''}
          </p>
        )}
      </div>
      {onRetry && (
        <Button variant="outline" size="sm" onClick={onRetry} className="mt-1">
          <RefreshCw className="h-3.5 w-3.5" />
          Retry request
        </Button>
      )}
    </Card>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
  className,
}: {
  icon?: React.ReactNode;
  title: string;
  description: string;
  action?: React.ReactNode;
  className?: string;
}) {
  return (
    <Card
      className={cn(
        'flex flex-col items-center justify-center gap-3 p-10 text-center',
        className
      )}
    >
      <div className="flex h-11 w-11 items-center justify-center rounded-xl bg-accent text-primary">
        {icon ?? <Inbox className="h-5 w-5" />}
      </div>
      <div className="space-y-1 max-w-md">
        <h3 className="text-sm font-semibold text-foreground">{title}</h3>
        <p className="text-xs text-muted-foreground leading-relaxed">{description}</p>
      </div>
      {action && <div className="mt-1">{action}</div>}
    </Card>
  );
}

export function DetailRow({
  label,
  value,
  mono = false,
}: {
  label: string;
  value: React.ReactNode;
  mono?: boolean;
}) {
  return (
    <div className="grid grid-cols-1 gap-1 py-2.5 sm:grid-cols-[150px_1fr] sm:gap-4 border-b border-border/60 last:border-b-0">
      <dt className="text-xs font-medium text-muted-foreground">{label}</dt>
      <dd className={cn('text-xs text-foreground break-all', mono && 'font-mono')}>
        {value ?? '—'}
      </dd>
    </div>
  );
}
