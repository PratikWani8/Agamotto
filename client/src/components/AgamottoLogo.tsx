import { cn } from '@/lib/utils';

export function AgamottoLogo({ collapsed = false }: { collapsed?: boolean }) {
  return (
    <div className="flex items-center gap-2.5 min-w-0">
      <img
        src="/agamotto_logo.png"
        alt="Agamotto logo"
        className="h-9 w-9 shrink-0 rounded-xl object-contain"
      />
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
