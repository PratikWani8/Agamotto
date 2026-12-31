import React, { createContext, useCallback, useContext, useEffect, useState } from 'react';
import { setInMemoryCsrfToken, setUnauthorizedHandler } from '@/services/api';
import { fetchMe, logoutApi } from './auth.service';
import type { Permission, PublicUser } from './types';

interface AuthContextValue {
  loading: boolean;
  authEnabled: boolean;
  authenticated: boolean;
  user: PublicUser | null;
  stepUpValid: boolean;
  stepUpExpiresAt: string | null;
  passkeysEnabled: boolean;
  allowOpenRegistration: boolean;
  pendingMfaToken: string | null;
  setPendingMfaToken: (token: string | null) => void;
  can: (permission: Permission) => boolean;
  refreshAuth: () => Promise<void>;
  applyLoginSuccess: (user: PublicUser, csrfToken: string) => void;
  applyCsrfToken: (csrfToken: string) => void;
  applyStepUp: (expiresAt: string) => void;
  logout: () => Promise<void>;
}

const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [loading, setLoading] = useState(true);
  const [authEnabled, setAuthEnabled] = useState(true);
  const [authenticated, setAuthenticated] = useState(false);
  const [user, setUser] = useState<PublicUser | null>(null);
  const [stepUpValid, setStepUpValid] = useState(false);
  const [stepUpExpiresAt, setStepUpExpiresAt] = useState<string | null>(null);
  const [passkeysEnabled, setPasskeysEnabled] = useState(false);
  const [allowOpenRegistration, setAllowOpenRegistration] = useState(false);
  const [pendingMfaToken, setPendingMfaToken] = useState<string | null>(null);

  const clearSessionState = useCallback(() => {
    setAuthenticated(false);
    setUser(null);
    setStepUpValid(false);
    setStepUpExpiresAt(null);
    setInMemoryCsrfToken(null);
  }, []);

  const refreshAuth = useCallback(async () => {
    try {
      const me = await fetchMe();
      setAuthEnabled(me.auth_enabled);
      setAuthenticated(me.authenticated);
      setUser(me.user);
      setStepUpValid(me.step_up_valid);
      setStepUpExpiresAt(me.step_up_expires_at);
      setPasskeysEnabled(me.passkeys_enabled);
      setAllowOpenRegistration(me.allow_open_registration);
      // Keep CSRF token strictly in memory — never localStorage/sessionStorage.
      setInMemoryCsrfToken(me.csrf_token);
    } catch {
      // Fail closed if backend is unreachable.
      clearSessionState();
    } finally {
      setLoading(false);
    }
  }, [clearSessionState]);

  useEffect(() => {
    void refreshAuth();
  }, [refreshAuth]);

  useEffect(() => {
    setUnauthorizedHandler(() => {
      clearSessionState();
    });
    return () => setUnauthorizedHandler(null);
  }, [clearSessionState]);

  const applyLoginSuccess = useCallback((nextUser: PublicUser, csrfToken: string) => {
    setAuthenticated(true);
    setUser(nextUser);
    setPendingMfaToken(null);
    setInMemoryCsrfToken(csrfToken);
    setStepUpValid(true);
  }, []);

  const applyCsrfToken = useCallback((csrfToken: string) => {
    setInMemoryCsrfToken(csrfToken);
  }, []);

  const applyStepUp = useCallback((expiresAt: string) => {
    setStepUpValid(true);
    setStepUpExpiresAt(expiresAt);
  }, []);

  const logout = useCallback(async () => {
    try {
      await logoutApi();
    } catch {
      // Clear local state regardless of network result.
    } finally {
      clearSessionState();
    }
  }, [clearSessionState]);

  const can = useCallback(
    (permission: Permission) => {
      if (!authEnabled && !authenticated) return true;
      return Boolean(user?.permissions.includes(permission));
    },
    [authEnabled, authenticated, user]
  );

  return (
    <AuthContext.Provider
      value={{
        loading,
        authEnabled,
        authenticated,
        user,
        stepUpValid,
        stepUpExpiresAt,
        passkeysEnabled,
        allowOpenRegistration,
        pendingMfaToken,
        setPendingMfaToken,
        can,
        refreshAuth,
        applyLoginSuccess,
        applyCsrfToken,
        applyStepUp,
        logout,
      }}
    >
      {children}
    </AuthContext.Provider>
  );
}

export function useAuth() {
  const ctx = useContext(AuthContext);
  if (!ctx) throw new Error('useAuth must be used inside AuthProvider');
  return ctx;
}
