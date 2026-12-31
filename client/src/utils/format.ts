import { format, formatDistanceToNow, isValid, parseISO } from 'date-fns';

export function formatDateTime(value: string | null | undefined): string {
  if (!value) return '—';
  const date = parseISO(value);
  if (!isValid(date)) return value;
  return format(date, 'MMM d, yyyy HH:mm:ss');
}

export function formatShortDate(value: string | null | undefined): string {
  if (!value) return '—';
  const date = parseISO(value);
  if (!isValid(date)) return value;
  return format(date, 'MMM d, HH:mm');
}

export function formatRelativeTime(value: string | null | undefined): string {
  if (!value) return '—';
  const date = parseISO(value);
  if (!isValid(date)) return value;
  return formatDistanceToNow(date, { addSuffix: true });
}

export function formatEnumLabel(value: string | null | undefined): string {
  if (!value) return '—';
  return value
    .toLowerCase()
    .split('_')
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(' ');
}

export function truncateId(id: string | null | undefined, length = 12): string {
  if (!id) return '—';
  if (id.length <= length) return id;
  return `${id.slice(0, length)}…`;
}

export function truncateHash(hash: string | null | undefined, lead = 8, tail = 6): string {
  if (!hash) return '—';
  if (hash.length <= lead + tail + 3) return hash;
  return `${hash.slice(0, lead)}…${hash.slice(-tail)}`;
}

export function isAgentRecentlyActive(status: string, lastSeenAt: string | null | undefined): boolean {
  if (status === 'ACTIVE') return true;
  if (status === 'DISCONNECTED' || !lastSeenAt) return false;
  return false;
}
