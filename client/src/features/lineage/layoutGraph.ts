import { MarkerType, type Edge } from '@xyflow/react';
import type { LineageGraph, LineageNode } from '@/types/api';
import { formatEnumLabel } from '@/utils/format';
import type { LineageFlowNode } from './LineageNodeCard';

export type LayoutDirection = 'LR' | 'TB';

const COL_GAP = 290;
const ROW_GAP = 128;

export function buildLineageLayout(
  graph: LineageGraph,
  options: {
    highlightTaint: boolean;
    selectedNodeId: string | null;
    direction?: LayoutDirection;
  }
): { nodes: LineageFlowNode[]; edges: Edge[] } {
  const { highlightTaint, selectedNodeId, direction = 'LR' } = options;
  const nodeMap = new Map<string, LineageNode>();
  graph.nodes.forEach((n) => nodeMap.set(n.id, n));

  // Compute topological depth via in-degree BFS; fallback for cycles gracefully
  const inDegree = new Map<string, number>();
  const adjacency = new Map<string, string[]>();
  graph.nodes.forEach((n) => {
    inDegree.set(n.id, 0);
    adjacency.set(n.id, []);
  });

  graph.edges.forEach((e) => {
    if (nodeMap.has(e.source) && nodeMap.has(e.target)) {
      adjacency.get(e.source)!.push(e.target);
      inDegree.set(e.target, (inDegree.get(e.target) ?? 0) + 1);
    }
  });

  const depth = new Map<string, number>();
  const queue: string[] = [];
  inDegree.forEach((deg, id) => {
    if (deg === 0) {
      depth.set(id, 0);
      queue.push(id);
    }
  });

  let cursor = 0;
  while (cursor < queue.length) {
    const curr = queue[cursor++];
    const currDepth = depth.get(curr) ?? 0;
    for (const next of adjacency.get(curr) ?? []) {
      const nextDepth = Math.max(depth.get(next) ?? 0, currDepth + 1);
      depth.set(next, nextDepth);
      const remaining = (inDegree.get(next) ?? 1) - 1;
      inDegree.set(next, remaining);
      if (remaining === 0) queue.push(next);
    }
  }

  // Assign deterministic fallback layer for any cyclic nodes
  const typeOrder: Record<string, number> = {
    source: 0,
    agent: 1,
    session: 2,
    file: 3,
    decision: 4,
  };
  graph.nodes.forEach((n) => {
    if (!depth.has(n.id)) {
      depth.set(n.id, typeOrder[n.type] ?? 0);
    }
  });

  const columns = new Map<number, LineageNode[]>();
  graph.nodes.forEach((n) => {
    const d = depth.get(n.id) ?? 0;
    if (!columns.has(d)) columns.set(d, []);
    columns.get(d)!.push(n);
  });

  const maxRows = Math.max(1, ...Array.from(columns.values()).map((c) => c.length));

  const nodes: LineageFlowNode[] = [];
  Array.from(columns.entries())
    .sort(([a], [b]) => a - b)
    .forEach(([colIdx, colNodes]) => {
      const sorted = [...colNodes].sort((a, b) => a.label.localeCompare(b.label));
      const offset = ((maxRows - sorted.length) * ROW_GAP) / 2;

      sorted.forEach((n, rowIdx) => {
        const isTainted = n.taint_state === 'TAINTED';
        const x = direction === 'LR' ? colIdx * COL_GAP : rowIdx * 250;
        const y = direction === 'LR' ? offset + rowIdx * ROW_GAP : colIdx * 155;

        nodes.push({
          id: n.id,
          type: 'agamottoNode',
          position: { x, y },
          data: {
            label: n.label,
            nodeType: n.type,
            taintState: n.taint_state,
            timestamp: n.timestamp,
            metadata: n.metadata ?? {},
            dimmed: highlightTaint && !isTainted,
            selectedNode: selectedNodeId === n.id,
          },
        });
      });
    });

  const edges: Edge[] = graph.edges
    .filter((e) => nodeMap.has(e.source) && nodeMap.has(e.target))
    .map((e) => {
      const sourceNode = nodeMap.get(e.source)!;
      const targetNode = nodeMap.get(e.target)!;
      const isTaintedEdge =
        sourceNode.taint_state === 'TAINTED' || targetNode.taint_state === 'TAINTED';
      const stroke = isTaintedEdge ? '#B1676A' : '#9B98B2';
      const dimmed = highlightTaint && !isTaintedEdge;

      return {
        id: e.id,
        source: e.source,
        target: e.target,
        label: formatEnumLabel(e.relationship),
        animated: isTaintedEdge && highlightTaint,
        markerEnd: {
          type: MarkerType.ArrowClosed,
          color: stroke,
          width: 16,
          height: 16,
        },
        style: {
          stroke,
          strokeWidth: isTaintedEdge ? 2.2 : 1.5,
          opacity: dimmed ? 0.18 : 1,
        },
        labelStyle: {
          fontSize: 10,
          fontWeight: 600,
          fill: isTaintedEdge ? '#8F4D50' : '#777483',
          opacity: dimmed ? 0.2 : 1,
        },
        labelBgStyle: {
          fill: 'var(--ag-surface)',
          fillOpacity: dimmed ? 0.15 : 0.92,
        },
        labelBgPadding: [5, 3],
        labelBgBorderRadius: 6,
      };
    });

  return { nodes, edges };
}
