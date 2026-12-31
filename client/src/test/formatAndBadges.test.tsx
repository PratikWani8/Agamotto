import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import {
  AgentStatusBadge,
  DecisionBadge,
  TaintBadge,
} from '@/components/StatusBadges';
import { formatEnumLabel, truncateHash, truncateId } from '@/utils/format';

describe('format helpers', () => {
  it('formats SCREAMING_SNAKE_CASE labels cleanly', () => {
    expect(formatEnumLabel('PULL_REQUEST_COMMENT')).toBe('Pull Request Comment');
    expect(formatEnumLabel('CLAUDE_CODE')).toBe('Claude Code');
    expect(formatEnumLabel(null)).toBe('—');
  });

  it('truncates long IDs and SHA-256 hashes predictably', () => {
    expect(truncateId('short', 12)).toBe('short');
    expect(truncateId('abcdefghijklmnopqrstuvwxyz', 10)).toBe('abcdefghij…');
    expect(truncateHash('0123456789abcdef0123456789abcdef', 6, 4)).toBe('012345…cdef');
  });
});

describe('status badges', () => {
  it('renders decision, taint, and agent status badges accurately', () => {
    render(
      <div>
        <DecisionBadge action="REFUSE" />
        <DecisionBadge action="ASK" />
        <DecisionBadge action="ACT" />
        <TaintBadge state="TAINTED" />
        <TaintBadge state="CLEAN" />
        <AgentStatusBadge status="DISCONNECTED" />
      </div>
    );

    expect(screen.getByText('REFUSE')).toBeInTheDocument();
    expect(screen.getByText('ASK')).toBeInTheDocument();
    expect(screen.getByText('ACT')).toBeInTheDocument();
    expect(screen.getByText('TAINTED')).toBeInTheDocument();
    expect(screen.getByText('CLEAN')).toBeInTheDocument();
    expect(screen.getByText('Disconnected')).toBeInTheDocument();
  });
});
