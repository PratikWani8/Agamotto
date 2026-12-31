import { memo } from 'react';
import { Handle, Position, type NodeProps, type Node } from '@xyflow/react';
import { Bot, FileCode2, Globe, History, Scale } from 'lucide-react';
import type { LineageNodeType, TaintState } from '@/types/api';
import { cn } from '@/lib/utils';

export interface LineageFlowNodeData extends Record<string, unknown> {
  label: string;
  nodeType: LineageNodeType;
  taintState: TaintState;
  timestamp: string;
  metadata: Record<string, unknown>;
  dimmed?: boolean;
  selectedNode?: boolean;
}

export type LineageFlowNode = Node<LineageFlowNodeData, 'agamottoNode'>;

const typeConfig: Record<
  LineageNodeType,
  { title: string; icon: React.ComponentType<{ className?: string }>; chipClass: string }
> = {
  source: {
    title: 'Source',
    icon: Globe,
    chipClass: 'bg-[#CAB6C2]/30 text-[#8F4D50] dark:text-[#DF9FA2]',
  },
  agent: {
    title: 'AI Agent',
    icon: Bot,
    chipClass: 'bg-[#655FA6]/12 text-[#655FA6] dark:text-[#B4AEE8]',
  },
  session: {
    title: 'Session',
    icon: History,
    chipClass: 'bg-[#B1B3C9]/25 text-[#524C91] dark:text-[#C5C7E0]',
  },
  file: {
    title: 'File',
    icon: FileCode2,
    chipClass: 'bg-[#229B70]/12 text-[#197856] dark:text-[#4ED2A3]',
  },
  decision: {
    title: 'Decision',
    icon: Scale,
    chipClass: 'bg-[#D99A38]/15 text-[#9E6B15] dark:text-[#F0BA63]',
  },
};

export const LineageNodeCard = memo(({ data }: NodeProps<LineageFlowNode>) => {
  const cfg = typeConfig[data.nodeType] ?? typeConfig.file;
  const Icon = cfg.icon;
  const isTainted = data.taintState === 'TAINTED';

  return (
    <div
      className={cn(
        'w-[216px] rounded-xl border bg-[var(--ag-surface)] p-3 shadow-card transition-all',
        isTainted
          ? 'border-[#B1676A]/65 ring-1 ring-[#B1676A]/20'
          : 'border-border',
        data.selectedNode && 'border-[#655FA6] ring-2 ring-[#655FA6]/30 shadow-elevated',
        data.dimmed && 'opacity-30'
      )}
    >
      <Handle
        type="target"
        position={Position.Left}
        className="!h-2.5 !w-2.5 !border-2 !border-[var(--ag-surface)] !bg-[#655FA6]"
      />
      <Handle
        type="target"
        id="top"
        position={Position.Top}
        className="!h-2 !w-2 !border-0 !bg-transparent"
      />

      <div className="flex items-center justify-between gap-2 mb-2">
        <span
          className={cn(
            'inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide',
            cfg.chipClass
          )}
        >
          <Icon className="h-3 w-3" />
          {cfg.title}
        </span>
        <span
          className={cn(
            'rounded-full px-1.5 py-0.5 text-[9px] font-bold tracking-wider',
            isTainted
              ? 'bg-[#B1676A]/15 text-[#8F4D50] dark:text-[#DF9FA2]'
              : 'bg-[#229B70]/12 text-[#197856] dark:text-[#4ED2A3]'
          )}
        >
          {data.taintState}
        </span>
      </div>

      <div className="font-mono text-[11.5px] font-semibold text-foreground leading-snug break-all line-clamp-2">
        {data.label}
      </div>

      <Handle
        type="source"
        position={Position.Right}
        className="!h-2.5 !w-2.5 !border-2 !border-[var(--ag-surface)] !bg-[#655FA6]"
      />
      <Handle
        type="source"
        id="bottom"
        position={Position.Bottom}
        className="!h-2 !w-2 !border-0 !bg-transparent"
      />
    </div>
  );
});

LineageNodeCard.displayName = 'LineageNodeCard';
