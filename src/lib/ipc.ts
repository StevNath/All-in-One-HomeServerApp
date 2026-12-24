import { invoke } from "@tauri-apps/api/core";
import { clearToken, emitSessionExpired, getToken } from "./session";

export type AppStatus = "unknown" | "up" | "down";

export interface MetricsDto {
  cpuPercent: number | null;
  memoryBytes: number | null;
  sampledAt: string;
}

export interface AppDto {
  id: string;
  name: string;
  url: string;
  container: string | null;
  openExternal: boolean;
  order: number;
  status: AppStatus;
  lastCheckedAt: string | null;
  metrics: MetricsDto | null;
}

export interface ProbeResultDto {
  id: string;
  status: AppStatus;
  lastCheckedAt: string;
  embedBlocked?: boolean;
}

export interface MetricsResultDto {
  id: string;
  metrics: MetricsDto | null;
}

export interface AuthTokenResult {
  sessionToken: string;
}

export interface AuthCheckResult {
  valid: boolean;
  needsSetup: boolean;
}

export interface AppAddParams {
  name: string;
  url: string;
  openExternal?: boolean;
  container?: string | null;
}

export interface AppUpdateParams {
  id: string;
  name?: string;
  url?: string;
  openExternal?: boolean;
  container?: string | null;
}

export interface EmbedOpenResult {
  url: string;
  strategy: "native" | "iframe";
}

export async function invokeWithSession<T>(
  cmd: string,
  args: Record<string, unknown> = {},
): Promise<T> {
  try {
    return await invoke<T>(cmd, { ...args, sessionToken: getToken() ?? "" });
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    if (msg === "Session expired") {
      clearToken();
      emitSessionExpired();
    }
    throw err;
  }
}

export const authSetup = (password: string): Promise<AuthTokenResult> =>
  invoke<AuthTokenResult>("auth_setup", { password });

export const authLogin = (password: string): Promise<AuthTokenResult> =>
  invoke<AuthTokenResult>("auth_login", { password });

export const authCheck = (): Promise<AuthCheckResult> =>
  invoke<AuthCheckResult>("auth_check", { sessionToken: getToken() ?? "" });

export const appList = (): Promise<{ apps: AppDto[] }> =>
  invokeWithSession<{ apps: AppDto[] }>("app_list");

export const appAdd = (params: AppAddParams): Promise<{ app: AppDto }> =>
  invokeWithSession<{ app: AppDto }>("app_add", { ...params });

export const appUpdate = (params: AppUpdateParams): Promise<{ app: AppDto }> =>
  invokeWithSession<{ app: AppDto }>("app_update", { ...params });

export const appDelete = (id: string): Promise<Record<string, never>> =>
  invokeWithSession<Record<string, never>>("app_delete", { id });

export const appReorder = (orderedIds: string[]): Promise<{ apps: AppDto[] }> =>
  invokeWithSession<{ apps: AppDto[] }>("app_reorder", { orderedIds });

export const settingsGet = (): Promise<{
  dockerHost: string | null;
  beszelUrl?: string | null;
}> => invokeWithSession<{ dockerHost: string | null; beszelUrl?: string | null }>("settings_get");

export const settingsSet = (
  dockerHost: string | null,
  beszelUrl: string | null,
  beszelIdentity?: string | null,
  beszelPassword?: string | null,
): Promise<Record<string, never>> =>
  invokeWithSession<Record<string, never>>("settings_set", {
    dockerHost,
    beszelUrl,
    beszelIdentity: beszelIdentity ?? null,
    beszelPassword: beszelPassword ?? null,
  });

export interface BeszelStatsDto {
  uptimeSeconds: number | null;
  cpuPercent: number | null;
  memoryUsedPercent: number | null;
  tempCelsius: number | null;
  diskPercent: number | null;
}

export const beszelStats = (): Promise<BeszelStatsDto> =>
  invokeWithSession<BeszelStatsDto>("beszel_stats");

export interface BeszelContainerDto {
  name: string;
  cpuPercent: number | null;
  memoryMb: number | null;
  status: string | null;
}

export const beszelContainers = (): Promise<{ containers: BeszelContainerDto[] }> =>
  invokeWithSession<{ containers: BeszelContainerDto[] }>("beszel_containers");

export const probeNow = (): Promise<{ results: ProbeResultDto[] }> =>
  invokeWithSession<{ results: ProbeResultDto[] }>("probe_now");

export const metricsNow = (): Promise<{ results: MetricsResultDto[] }> =>
  invokeWithSession<{ results: MetricsResultDto[] }>("metrics_now");

export const openExternal = (url: string): Promise<Record<string, never>> =>
  invoke<Record<string, never>>("open_external", { url });

export const embedOpen = (appId: string): Promise<EmbedOpenResult> =>
  invokeWithSession<EmbedOpenResult>("embed_open", { appId });

export const embedClose = (appId: string): Promise<Record<string, never>> =>
  invokeWithSession<Record<string, never>>("embed_close", { appId });
