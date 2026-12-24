import { useEffect, useState } from "preact/hooks";
import { settingsGet, settingsSet } from "../lib/ipc";

interface SettingsDialogProps {
  onClose: () => void;
  onSaved?: () => void;
}

const errText = (err: unknown) => (err instanceof Error ? err.message : String(err));

/** Global app settings: Docker host (per-container metrics) + Beszel (server stats).
 *  Not per-app — these affect the whole dashboard. */
export function SettingsDialog({ onClose, onSaved }: SettingsDialogProps) {
  const [dockerHost, setDockerHost] = useState("");
  const [beszelUrl, setBeszelUrl] = useState("");
  const [beszelIdentity, setBeszelIdentity] = useState("");
  const [beszelPassword, setBeszelPassword] = useState("");
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  useEffect(() => {
    let cancelled = false;
    settingsGet()
      .then((res) => {
        if (!cancelled) {
          setDockerHost(res.dockerHost ?? "");
          setBeszelUrl(res.beszelUrl ?? "");
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  async function save() {
    setBusy(true);
    setMsg(null);
    try {
      await settingsSet(
        dockerHost.trim() || null,
        beszelUrl.trim() || null,
        beszelIdentity.trim() || null,
        beszelPassword.trim() || null,
      );
      setBeszelPassword("");
      setMsg({ ok: true, text: "Tersimpan" });
      onSaved?.();
    } catch (err) {
      setMsg({ ok: false, text: errText(err) || "Gagal menyimpan pengaturan" });
    } finally {
      setBusy(false);
    }
  }

  return (
    <div class="settings-overlay" role="dialog" aria-modal="true" aria-label="Pengaturan Aplikasi">
      <div class="settings-dialog glass">
        <h2>Pengaturan Aplikasi</h2>
        <p class="field-hint">Pengaturan ini berlaku untuk seluruh dashboard, bukan per app.</p>
        <label>
          Docker Host
          <input
            type="text"
            placeholder="http://192.168.1.10:2375"
            value={dockerHost}
            onInput={(e) => setDockerHost((e.target as HTMLInputElement).value)}
          />
          <span class="field-hint">Docker Engine API untuk metrics per-container. Kosongkan untuk mematikan.</span>
        </label>
        <label>
          Beszel URL
          <input
            type="text"
            placeholder="http://192.168.1.18:8090"
            value={beszelUrl}
            onInput={(e) => setBeszelUrl((e.target as HTMLInputElement).value)}
          />
          <span class="field-hint">Hub Beszel untuk statistik server (uptime/CPU/RAM/temp).</span>
        </label>
        <label>
          Beszel Email / Username
          <input
            type="text"
            placeholder="admin@example.com"
            value={beszelIdentity}
            onInput={(e) => setBeszelIdentity((e.target as HTMLInputElement).value)}
          />
          <span class="field-hint">Akun login hub Beszel (PocketBase users).</span>
        </label>
        <label>
          Beszel Password
          <input
            type="password"
            placeholder="••••••••"
            value={beszelPassword}
            onInput={(e) => setBeszelPassword((e.target as HTMLInputElement).value)}
          />
          <span class="field-hint">Write-only: tidak di-prefill, disimpan di config lokal.</span>
        </label>
        <div class="panel-actions">
          <button type="button" onClick={save} disabled={busy}>
            {busy ? "Menyimpan..." : "Simpan"}
          </button>
          <button type="button" onClick={onClose} disabled={busy}>
            Tutup
          </button>
          {msg && (
            <span class={msg.ok ? "settings-ok" : "error"} role="status">
              {msg.text}
            </span>
          )}
        </div>
      </div>
    </div>
  );
}
