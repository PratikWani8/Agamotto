import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  ShieldAlert,
  ShieldCheck,
  ShieldOff,
  XCircle,
} from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import type {
  AgentStatus,
  ApprovalStatus,
  BlastRadius,
  DecisionAction,
  IntegrationStatus,
  RiskLevel,
  TaintState,
} from '@/types/api';

export function TaintBadge({ state }: { state: TaintState }) {
  if (state === 'TAINTED') {
    return (
      <Badge variant="mauve">
        <AlertTriangle className="h-3 w-3" />
        TAINTED
      </Badge>
    );
  }
  return (
    <Badge variant="success">
      <ShieldCheck className="h-3 w-3" />
      CLEAN
    </Badge>
  );
}

export function DecisionBadge({ action }: { action: DecisionAction }) {
  if (action === 'REFUSE') {
    return (
      <Badge variant="danger">
        <ShieldOff className="h-3 w-3" />
        REFUSE
      </Badge>
    );
  }
  if (action === 'ASK') {
    return (
      <Badge variant="warning">
        <ShieldAlert className="h-3 w-3" />
        ASK
      </Badge>
    );
  }
  return (
    <Badge variant="success">
      <CheckCircle2 className="h-3 w-3" />
      ACT
    </Badge>
  );
}

export function RiskBadge({ risk }: { risk: RiskLevel }) {
  switch (risk) {
    case 'CRITICAL':
    case 'HIGH':
      return <Badge variant="danger">{risk}</Badge>;
    case 'MEDIUM':
      return <Badge variant="warning">{risk}</Badge>;
    default:
      return <Badge variant="secondary">{risk}</Badge>;
  }
}

export function BlastRadiusBadge({ radius }: { radius: BlastRadius }) {
  return radius === 'HIGH' ? (
    <Badge variant="danger">HIGH IMPACT</Badge>
  ) : (
    <Badge variant="outline">LOW IMPACT</Badge>
  );
}

export function ApprovalStatusBadge({ status }: { status: ApprovalStatus }) {
  switch (status) {
    case 'APPROVED':
      return (
        <Badge variant="success">
          <CheckCircle2 className="h-3 w-3" />
          Approved
        </Badge>
      );
    case 'REJECTED':
      return (
        <Badge variant="danger">
          <XCircle className="h-3 w-3" />
          Rejected
        </Badge>
      );
    case 'EXPIRED':
      return (
        <Badge variant="outline">
          <Clock className="h-3 w-3" />
          Expired
        </Badge>
      );
    default:
      return (
        <Badge variant="warning">
          <Clock className="h-3 w-3" />
          Pending
        </Badge>
      );
  }
}

export function AgentStatusBadge({ status }: { status: AgentStatus }) {
  switch (status) {
    case 'ACTIVE':
      return (
        <Badge variant="success">
          <span className="h-1.5 w-1.5 rounded-full bg-[#229B70]" />
          Active
        </Badge>
      );
    case 'IDLE':
      return (
        <Badge variant="warning">
          <span className="h-1.5 w-1.5 rounded-full bg-[#D99A38]" />
          Idle
        </Badge>
      );
    default:
      return (
        <Badge variant="outline">
          <span className="h-1.5 w-1.5 rounded-full bg-[#777483]" />
          Disconnected
        </Badge>
      );
  }
}

export function IntegrationStatusBadge({ status }: { status: IntegrationStatus }) {
  switch (status) {
    case 'ACTIVE':
      return <Badge variant="success">Active</Badge>;
    case 'DEGRADED':
      return <Badge variant="warning">Degraded</Badge>;
    default:
      return <Badge variant="outline">Disabled</Badge>;
  }
}
