export type Route = "setup" | "login" | "dashboard";

export interface RouteInput {
  needsSetup: boolean;
  hasToken: boolean;
  tokenValid: boolean;
}

export function decideRoute({ needsSetup, hasToken, tokenValid }: RouteInput): Route {
  if (needsSetup) return "setup";
  if (!hasToken || !tokenValid) return "login";
  return "dashboard";
}
