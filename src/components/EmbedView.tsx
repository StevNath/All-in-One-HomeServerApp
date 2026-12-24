interface EmbedViewProps {
  name: string;
  url: string;
  onBack: () => void;
}

export function EmbedView({ name, url, onBack }: EmbedViewProps) {
  return (
    <div class="embed-view">
      <div class="embed-bar">
        <button type="button" class="icon-btn" onClick={onBack} aria-label="Kembali ke daftar">
          ‹ Kembali
        </button>
        <span class="embed-title">{name}</span>
      </div>
      <iframe class="embed-frame" src={url} title={name} />
    </div>
  );
}
