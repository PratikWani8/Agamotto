import { cn } from '@/lib/utils';

export function AgamottoLogo({ collapsed = false }: { collapsed?: boolean }) {
  return (
    <div className="flex items-center gap-2.5 min-w-0">
      <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-xl bg-[#655FA6] text-white shadow-sm">
        <svg
          viewBox="0 0 24 24"
          className="h-5 w-5"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M12 2.5L19.5 6V12.2C19.5 16.7 16.3 20.3 12 21.5C7.7 20.3 4.5 16.7 4.5 12.2V6L12 2.5Z" />
          <path d="M8 12C9.1 10.2 10.5 9.3 12 9.3C13.5 9.3 14.9 10.2 16 12C14.9 13.8 13.5 14.7 12 14.7C10.5 14.7 9.1 13.8 8 12Z" />
          <circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none" />
        </svg>
      </div>
      {!collapsed && (
        <div className={cn('min-w-0 leading-tight')}>
          <div className="truncate text-[15px] font-bold tracking-tight text-foreground">
            Agamotto
          </div>
          <div className="truncate text-[11px] font-medium text-muted-foreground">
            Security Console
          </div>
        </div>
      )}
    </div>
  );
}
