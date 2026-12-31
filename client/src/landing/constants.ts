export const REPO_URL = 'https://github.com/PratikWani8/Agamotto';
export const DOCS_URL = 'https://github.com/PratikWani8/Agamotto#readme';
export const CLIENT_DOCS_URL = 'https://github.com/PratikWani8/Agamotto/blob/main/client/README.md';
export const SERVER_BRANCH_URL = 'https://github.com/PratikWani8/Agamotto/tree/server';

export const LANDING_NAV_ITEMS = [
  { id: 'product', label: 'Product' },
  { id: 'how-it-works', label: 'How It Works' },
  { id: 'security', label: 'Security' },
  { id: 'integrations', label: 'Integrations' },
  { id: 'documentation', label: 'Documentation', href: DOCS_URL, external: true },
] as const;

export const DECISION_META = {
  ACT: {
    color: '#48C99A',
    softBg: 'rgba(72, 201, 154, 0.08)',
    border: 'rgba(72, 201, 154, 0.28)',
    label: 'ACT',
    subtitle: 'Proceed cleanly',
  },
  ASK: {
    color: '#E8B45D',
    softBg: 'rgba(232, 180, 93, 0.08)',
    border: 'rgba(232, 180, 93, 0.28)',
    label: 'ASK',
    subtitle: 'Human authorization',
  },
  REFUSE: {
    color: '#F16F79',
    softBg: 'rgba(241, 111, 121, 0.08)',
    border: 'rgba(241, 111, 121, 0.3)',
    label: 'REFUSE',
    subtitle: 'Blocked before execution',
  },
} as const;
