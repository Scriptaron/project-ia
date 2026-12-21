import { useEffect, useRef, useState } from "react";
import {
  chatSendStream,
  personaGet,
  settingsGet,
  settingsSet,
  type Persona,
  type Settings,
} from "./lib/ipc";
import { terminalState } from "./lib/terminal";
import { resizeFor } from "./lib/window";
import "./App.css";

type Mode = "glyph" | "panel";
type ChatLine = { id: number; role: "user" | "assistant"; text: string };

function App() {
  const [mode, setMode] = useState<Mode>("glyph");
  const [draft, setDraft] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [busy, setBusy] = useState(false);
  const [focused, setFocused] = useState(false);
  const [persona, setPersona] = useState<Persona | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [modelDraft, setModelDraft] = useState("");
  const nextId = useRef(0);

  useEffect(() => {
    personaGet()
      .then((loaded) => {
        setPersona(loaded);
        setLines([{ id: nextId.current++, role: "assistant", text: loaded.greeting }]);
      })
      .catch((error: unknown) => {
        setLines([
          {
            id: nextId.current++,
            role: "assistant",
            text: `erro ao ler persona: ${String(error)}`,
          },
        ]);
      });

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
          line.id === replyId ? { ...line, text: `erro: ${String(error)}` } : line
        )
      );
    } finally {
      setBusy(false);
    }
  }

  const state = terminalState(busy, focused);

  return (
    <main className={`container ${mode}`}>
      <header className="brand">
        <span className="mark" aria-hidden="true" />
        <span className="name">{persona?.name ?? "I.A"}</span>
        <span className={`status ${state}`}>PRESENTE</span>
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

      <section className={`terminal ${state}`} data-state={state} aria-label="terminal">
        <div className="log">
          {lines.map((line) => (
            <p key={line.id} className={line.role}>{line.text}</p>
          ))}
          <p className="echo" aria-hidden="true" />
        </div>
      </section>

      <div className="prompt">
        <span className="sigil" aria-hidden="true">›</span>
        <input
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onFocus={() => setFocused(true)}
          onBlur={() => setFocused(false)}
          onKeyDown={(e) => e.key === "Enter" && send()}
          disabled={busy}
          placeholder="fale com o I.A"
          aria-label="Mensagem"
        />
        <span className={`caret ${state}`} aria-hidden="true" />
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
        <button type="button" className="ghost" onClick={toggleMode}>
          {mode === "glyph" ? "abrir painel" : "recolher"}
        </button>
      </div>
    </main>
  );
}

export default App;
