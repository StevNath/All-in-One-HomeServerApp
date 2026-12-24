import { useState } from "preact/hooks";
import { appAdd, appUpdate, type AppDto } from "../lib/ipc";

interface AppFormProps {
  mode: "add" | "edit";
  initial?: AppDto;
  onSaved: (app: AppDto) => void;
  onCancel: () => void;
}

const errText = (err: unknown) => (err instanceof Error ? err.message : String(err));

export function AppForm({ mode, initial, onSaved, onCancel }: AppFormProps) {
  const [name, setName] = useState(initial?.name ?? "");
  const [url, setUrl] = useState(initial?.url ?? "");
  const [container, setContainer] = useState(initial?.container ?? "");
  const [openExternal, setOpenExternal] = useState(initial?.openExternal ?? false);
  const [nameErr, setNameErr] = useState<string | null>(null);
  const [urlErr, setUrlErr] = useState<string | null>(null);
  const [banner, setBanner] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function submit(e: Event) {
    e.preventDefault();
    setNameErr(null);
    setUrlErr(null);
    setBanner(null);
    let invalid = false;
    if (!name.trim()) {
      setNameErr("Nama wajib diisi");
      invalid = true;
    }
    if (!url.trim()) {
      setUrlErr("Alamat wajib diisi");
      invalid = true;
    }
    if (invalid) return;

    const trimmedContainer = container.trim();
    setBusy(true);
    try {
      let saved: AppDto;
      if (mode === "add") {
        const res = await appAdd({
          name: name.trim(),
          url: url.trim(),
          container: trimmedContainer || null,
          openExternal,
        });
        saved = res.app;
      } else {
        const changed: Parameters<typeof appUpdate>[0] = { id: initial!.id };
        if (name.trim() !== initial!.name) changed.name = name.trim();
        if (url.trim() !== initial!.url) changed.url = url.trim();
        if ((trimmedContainer || null) !== (initial!.container ?? null)) {
          changed.container = trimmedContainer || null;
        }
        if (openExternal !== initial!.openExternal) changed.openExternal = openExternal;
        const res = await appUpdate(changed);
        saved = res.app;
      }
      onSaved(saved);
    } catch (err) {
      const msg = errText(err);
      if (msg === "Invalid URL") setUrlErr(msg);
      else if (msg.startsWith("An app named ")) setNameErr(msg);
      else if (msg.startsWith("Name must be")) setNameErr(msg);
      else setBanner(msg || "Gagal menyimpan app");
    } finally {
      setBusy(false);
    }
  }

  return (
    <form class="app-form glass" onSubmit={submit} noValidate>
      <h2>{mode === "add" ? "Tambah App" : "Edit App"}</h2>
      {banner && (
        <p class="banner-error" role="alert">
          {banner}
        </p>
      )}
      <label>
        Nama
        <input
          type="text"
          maxLength={64}
          value={name}
          onInput={(e) => setName((e.target as HTMLInputElement).value)}
          aria-invalid={nameErr ? "true" : undefined}
        />
      </label>
      {nameErr && (
        <p class="error" role="alert">
          {nameErr}
        </p>
      )}
      <label>
        Alamat
        <input
          type="text"
          placeholder="192.168.1.10:8096"
          value={url}
          onInput={(e) => setUrl((e.target as HTMLInputElement).value)}
          aria-invalid={urlErr ? "true" : undefined}
        />
      </label>
      {urlErr && (
        <p class="error" role="alert">
          {urlErr}
        </p>
      )}
      <label>
        Container (opsional)
        <input
          type="text"
          placeholder="jellyfin"
          value={container}
          onInput={(e) => setContainer((e.target as HTMLInputElement).value)}
        />
      </label>
      <label class="checkbox">
        <input
          type="checkbox"
          checked={openExternal}
          onChange={(e) => setOpenExternal((e.target as HTMLInputElement).checked)}
        />
        Selalu buka di browser eksternal
      </label>
      <div class="panel-actions">
        <button type="submit" disabled={busy}>
          {busy ? "Menyimpan..." : "Simpan"}
        </button>
        <button type="button" onClick={onCancel} disabled={busy}>
          Batal
        </button>
      </div>
    </form>
  );
}
