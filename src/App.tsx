import { useEffect, useRef, useState } from "react";
import { chatSendStream, ping, settingsGet, settingsSet, type Settings } from "./lib/ipc";
import { resizeFor } from "./lib/window";
import "./App.css";

type Mode = "glyph" | "panel";
type ChatLine = { id: number; role: "user" | "assistant"; text: string };

function App() {
  const [status, setStatus] = useState("");
  const [mode, setMode] = useState<Mode>("glyph");
  const [draft, setDraft] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [busy, setBusy] = useState(false);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [modelDraft, setModelDraft] = useState("");
  const nextId = useRef(0);
  const connected = status === "pong";

  useEffect(() => {
    settingsGet()
      .then((loaded) => {
        setSettings(loaded);
        setModelDraft(loaded.model);
      })
      .catch(() => {});
  }, []);

  function saveModel() {
    const model = modelDraft.trim();
    if (!settings || !model || model === settings.model) return;
    const next = { ...settings, model };
    void settingsSet(next)
      .then(() => setSettings(next))
      .catch(() => {});
  }

  async function connect() {
    setStatus(await ping());
  }

  function toggleMode() {
    const next: Mode = mode === "glyph" ? "panel" : "glyph";
    setMode(next);
    void resizeFor(next);
  }

  async function send() {
    const text = draft.trim();
    if (!text || busy) return;
    setDraft("");
    setBusy(true);
    const userId = nextId.current++;
    const replyId = nextId.current++;
    setLines((prev) => [
      ...prev,
      { id: userId, role: "user", text },
      { id: replyId, role: "assistant", text: "" },
    ]);
    try {
      await chatSendStream(text, (token) => {
        setLines((prev) =>
          prev.map((line) =>
            line.id === replyId ? { ...line, text: line.text + token } : line
          )
        );
      });
    } catch (error) {
      setLines((prev) =>
        prev.map((line) =>
          line.id === replyId ? { ...line, text: `Erro: ${String(error)}` } : line
        )
      );
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className={`container ${mode}`}>
      <header className="brand">
        <span className="mark" aria-hidden="true" />
        <span className="name">I.A</span>
        <span className={`status ${connected ? "on" : ""}`}>
          {connected ? "PRESENTE" : "AGUARDANDO"}
        </span>
      </header>

      {mode === "panel" && (
        <div className="model-row" title="Reinicie o app para aplicar">
          <span>modelo</span>
          <input
            value={modelDraft}
            onChange={(e) => setModelDraft(e.target.value)}
            onBlur={saveModel}
            onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
            placeholder="modelo local"
          />
        </div>
      )}

      <section className="bubble" aria-label="conversa">
        <div className="log">
          {lines.map((line) => (
            <p key={line.id} className={line.role}>{line.text}</p>
          ))}
        </div>
      </section>

      <div className="composer">
        <input
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && send()}
          disabled={busy}
          placeholder="fale com o I.A"
        />
        <button
          type="button"
          className="send"
          onClick={send}
          disabled={busy || !draft.trim()}
          aria-label="Enviar"
        >
          ↑
        </button>
      </div>

      <div className="controls">
        <button type="button" className="ghost" onClick={connect}>conectar</button>
        <button
          type="button"
          className="ghost"
          onClick={toggleMode}
        >
          {mode === "glyph" ? "abrir painel" : "recolher"}
        </button>
      </div>
    </main>
  );
}

export default App;
