let token: string | null = null;

export function getToken(): string | null {
  return token;
}

export function setToken(next: string): void {
  token = next;
}

export function clearToken(): void {
  token = null;
}

export function emitSessionExpired(): void {
  if (typeof window !== "undefined") {
    window.dispatchEvent(new CustomEvent("session-expired"));
  }
}

/** Full logout: clear token locally and notify app to re-route to login. */
export function logout(): void {
  clearToken();
  emitSessionExpired();
}
