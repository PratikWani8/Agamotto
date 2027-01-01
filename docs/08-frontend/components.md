# Components

Key reusable UI modules inside `client/src/`:

- **Layout (`client/src/layouts/AppLayout.tsx`)**: Persistent collapsible sidebar, mobile drawer, global search trigger (`Ctrl+K`), live `/health` status pills, theme toggle, notification popover, and authenticated user menu (`user.display_name`, `user.email`, initials, sign-out).
- **Auth UI (`client/src/auth/`)**:
  - `AuthShell.tsx`: Centered card layout with top-left back navigation (`backTo`, `backLabel`).
  - `ProtectedRoute.tsx`: Redirects unauthenticated users to `/auth/login`.
  - `StepUpModal.tsx`: Re-authentication modal for critical operations.
  - `LoginPage.tsx`, `RegisterPage.tsx` (password strength meter + auto sign-in), `MfaChallengePage.tsx`, `ForgotPasswordPage.tsx`, `ResetPasswordPage.tsx`, `SecuritySettingsPage.tsx`.
- **Lineage (`client/src/features/lineage/`)**:
  - `LineageNodeCard.tsx`: Custom React Flow node card colored by taint state.
  - `layoutGraph.ts`: Deterministic topological DAG layout helper (unit-tested in `lineageLayout.test.ts`).
- **Shared Components (`client/src/components/`)**:
  - `AgamottoLogo.tsx`, `ErrorBoundary.tsx`, `GlobalSearch.tsx`, `StateViews.tsx` (explicit loading/empty/error states), `StatusBadges.tsx`.
  - `ui/`: Radix-backed primitives (`badge`, `button`, `card`, `controls`, `interactive`, `overlay`, `table`).

## Related Documentation

- [Dashboard](./dashboard.md)
- [Frontend Services](./frontend-services.md)
