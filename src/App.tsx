import { useState } from "react";
import { chatSend, ping } from "./lib/ipc";
import "./App.css";

type Mode = "glyph" | "panel";
type ChatLine = { role: "user" | "assistant"; text: string };

function App() {
  const [status, setStatus] = useState("");
  const [mode, setMode] = useState<Mode>("glyph");
  const [draft, setDraft] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [busy, setBusy] = useState(false);

  async function connect() {
    setStatus(await ping());
  }

  async function send() {
    const text = draft.trim();
    if (!text || busy) return;
    setDraft("");
    setBusy(true);
    setLines((prev) => [...prev, { role: "user", text }]);
    try {
      const reply = await chatSend(text);
      setLines((prev) => [...prev, { role: "assistant", text: reply }]);
    } catch (error) {
      setLines((prev) => [...prev, { role: "assistant", text: String(error) }]);
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className={`container ${mode}`}>
      <h1>I.A</h1>
      <button type="button" onClick={connect}>Conectar</button>
      <p>{status === "pong" ? "conectado" : status}</p>
      <button type="button" onClick={() => setMode(mode === "glyph" ? "panel" : "glyph")}>
        {mode === "glyph" ? "Abrir painel" : "Recolher"}
      </button>

      {mode === "panel" && (
        <section className="chat">
          <div className="log">
            {lines.map((line, i) => (
              <p key={i} className={line.role}>{line.text}</p>
            ))}
          </div>
          <div className="composer">
            <input
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && send()}
              disabled={busy}
              placeholder="Fale com o I.A"
            />
            <button type="button" onClick={send} disabled={busy || !draft.trim()}>
              Enviar
            </button>
          </div>
        </section>
      )}
    </main>
  );
}

export default App;