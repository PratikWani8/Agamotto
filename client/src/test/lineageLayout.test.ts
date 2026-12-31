import { describe, expect, it } from 'vitest';
import { buildLineageLayout } from '@/features/lineage/layoutGraph';
import type { LineageGraph } from '@/types/api';

describe('buildLineageLayout', () => {
  const sampleGraph: LineageGraph = {
    nodes: [
      {
        id: 'src-1',
        type: 'source',
        label: 'GitHub Issue #42',
        taint_state: 'TAINTED',
        timestamp: '2026-12-31T08:00:00Z',
        metadata: {},
      },
      {
        id: 'agent-1',
        type: 'agent',
        label: 'Claude Code',
        taint_state: 'TAINTED',
        timestamp: '2026-12-31T08:01:00Z',
        metadata: {},
      },
      {
        id: 'file-1',
        type: 'file',
        label: 'fix_plan.md',
        taint_state: 'TAINTED',
        timestamp: '2026-12-31T08:02:00Z',
        metadata: {},
      },
      {
        id: 'file-2',
        type: 'file',
        label: 'README.md',
        taint_state: 'CLEAN',
        timestamp: '2026-12-31T08:00:30Z',
        metadata: {},
      },
    ],
    edges: [
      {
        id: 'e-1',
        source: 'src-1',
        target: 'agent-1',
        relationship: 'INGESTED',
        timestamp: '2026-12-31T08:01:00Z',
      },
      {
        id: 'e-2',
        source: 'agent-1',
        target: 'file-1',
        relationship: 'WROTE',
        timestamp: '2026-12-31T08:02:00Z',
      },
    ],
  };

  it('orders nodes left-to-right by topological depth without inventing edges', () => {
    const { nodes, edges } = buildLineageLayout(sampleGraph, {
      highlightTaint: false,
      selectedNodeId: null,
      direction: 'LR',
    });

    expect(nodes).toHaveLength(4);
    expect(edges).toHaveLength(2);

    const src = nodes.find((n) => n.id === 'src-1')!;
    const agent = nodes.find((n) => n.id === 'agent-1')!;
    const file = nodes.find((n) => n.id === 'file-1')!;

    expect(src.position.x).toBeLessThan(agent.position.x);
    expect(agent.position.x).toBeLessThan(file.position.x);
  });

  it('dims clean nodes when taint highlighting is active', () => {
    const { nodes, edges } = buildLineageLayout(sampleGraph, {
      highlightTaint: true,
      selectedNodeId: 'file-1',
    });

    const cleanFile = nodes.find((n) => n.id === 'file-2')!;
    const taintedFile = nodes.find((n) => n.id === 'file-1')!;

    expect(cleanFile.data.dimmed).toBe(true);
    expect(taintedFile.data.dimmed).toBe(false);
    expect(taintedFile.data.selectedNode).toBe(true);
    expect(edges.every((e) => e.animated)).toBe(true);
  });

  it('ignores edges pointing to missing nodes', () => {
    const { edges } = buildLineageLayout(
      {
        nodes: sampleGraph.nodes.slice(0, 1),
        edges: [
          {
            id: 'dangling',
            source: 'src-1',
            target: 'missing-node',
            relationship: 'INGESTED',
            timestamp: '2026-12-31T08:00:00Z',
          },
        ],
      },
      { highlightTaint: false, selectedNodeId: null }
    );

    expect(edges).toHaveLength(0);
  });
});
