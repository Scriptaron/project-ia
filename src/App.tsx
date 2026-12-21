import { useEffect, useRef, useState, type CSSProperties } from "react";
import {
  chatSendStream,
  personaGet,
  settingsGet,
  settingsSet,
  type Persona,
  type Settings,
} from "./lib/ipc";
import {
  faceBottomPercent,
  frameFile,
  frameFor,
  lastAssistantFor,
  mouthFile,
  mouthFor,
} from "./lib/avatar";
import { terminalState } from "./lib/terminal";
import { resizeFor } from "./lib/window";
import frameIdle from "./assets/nextrap/v1/pose_idle.png";
import frameHappy from "./assets/nextrap/v1/pose_happy.png";
import frameSleepy from "./assets/nextrap/v1/pose_sleepy.png";
import frameThinking from "./assets/nextrap/v1/pose_thinking.png";
import frameCorrupted from "./assets/nextrap/v1/pose_corrupted.png";
import frameHeadpat from "./assets/nextrap/v1/pose_headpat.png";
import mouthClosed from "./assets/nextrap/v1/mouth-layer-0.png";
import mouthMid from "./assets/nextrap/v1/mouth-layer-1.png";
import mouthOpen from "./assets/nextrap/v1/mouth-layer-2.png";
import "./App.css";

type Mode = "glyph" | "panel";
type ChatLine = { id: number; role: "user" | "assistant"; text: string };

const ASSET_FILES: Record<string, string> = {
  "pose_idle.png": frameIdle,
  "pose_happy.png": frameHappy,
  "pose_sleepy.png": frameSleepy,
  "pose_thinking.png": frameThinking,
  "pose_corrupted.png": frameCorrupted,
  "pose_headpat.png": frameHeadpat,
  "mouth-layer-0.png": mouthClosed,
  "mouth-layer-1.png": mouthMid,
  "mouth-layer-2.png": mouthOpen,
};

function App() {
  const [mode, setMode] = useState<Mode>("glyph");
  const [draft, setDraft] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [busy, setBusy] = useState(false);
  const [focused, setFocused] = useState(false);
  const [failed, setFailed] = useState(false);
  const [showHistory, setShowHistory] = useState(false);
  const [tokens, setTokens] = useState(0);
  const [persona, setPersona] = useState<Persona | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [modelDraft, setModelDraft] = useState("");
  const nextId = useRef(0);

  useEffect(() => {
    personaGet()
      .then((loaded) => {
        setPersona(loaded);
        setLines((prev) =>
          prev.length
            ? prev
            : [{ id: nextId.current++, role: "assistant", text: loaded.greeting }]
        );
      })
      .catch((error: unknown) => {
        setFailed(true);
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
    setFailed(false);
    setShowHistory(false);
    setTokens(0);
    const userId = nextId.current++;
    const replyId = nextId.current++;
    setLines((prev) => [
      ...prev,
      { id: userId, role: "user", text },
      { id: replyId, role: "assistant", text: "" },
    ]);
    try {
      await chatSendStream(text, (token) => {
        setTokens((count) => count + 1);
        setLines((prev) =>
          prev.map((line) =>
            line.id === replyId ? { ...line, text: line.text + token } : line
          )
        );
      });
    } catch (error) {
      setFailed(true);
      setLines((prev) =>
        prev.map((line) =>
          line.id === replyId ? { ...line, text: `erro: ${String(error)}` } : line
        )
      );
    } finally {
      setBusy(false);
    }
  }

  const state = failed ? "error" : terminalState(busy, focused);
  const frame = ASSET_FILES[frameFile(frameFor(state)) ?? ""] ?? frameIdle;
  const mouth =
    ASSET_FILES[mouthFile(mouthFor((tokens % 3) / 2)) ?? ""] ?? mouthClosed;
  const layout = { "--face-bottom": `${faceBottomPercent()}%` } as CSSProperties;
  const speech = lastAssistantFor(lines);

  const promptNode = (
    <div className="prompt">
      <span className="sigil" aria-hidden="true">›</span>
      <input
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onKeyDown={(e) => e.key === "Enter" && send()}
        disabled={busy}
        placeholder="fale com o Nextrap"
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
  );

  return (
    <main className={`container ${mode}`} style={layout}>
      <div className="nextrap" aria-hidden="true">
        <img className="pose" src={frame} alt="" />
        {state === "speaking" && <img className="mouth" src={mouth} alt="" />}
      </div>

      <header className="brand">
        <span className="name">{persona?.name ?? "I.A"}</span>
        <span className={`status ${state}`}>PRESENTE</span>
        <button
          type="button"
          className="ghost compact"
          onClick={() => setShowHistory((visible) => !visible)}
        >
          {showHistory ? "fechar" : "conversa"}
        </button>
      </header>

      {showHistory ? (
        <section className="history" aria-label="histórico da conversa">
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
          <div className="log">
            {lines.map((line) => (
              <p key={line.id} className={line.role}>{line.text}</p>
            ))}
          </div>
        </section>
      ) : (
        <section className={`bubble ${state}`} data-state={state} aria-label="fala do Nextrap">
          {speech || "..."}
        </section>
      )}

      {promptNode}

      <div className="controls">
        <button type="button" className="ghost compact" onClick={toggleMode}>
          {mode === "glyph" ? "abrir painel" : "recolher"}
        </button>
      </div>
    </main>
  );
}

export default App;
