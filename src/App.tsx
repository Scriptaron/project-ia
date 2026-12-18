import { useRef, useState } from "react";
import { chatSendStream, ping } from "./lib/ipc";
import "./App.css";

type Mode = "glyph" | "panel";
type ChatLine = { id: number; role: "user" | "assistant"; text: string };

function App() {
  const [status, setStatus] = useState("");
  const [mode, setMode] = useState<Mode>("glyph");
  const [draft, setDraft] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [busy, setBusy] = useState(false);
  const nextId = useRef(0);

  async function connect() {
    setStatus(await ping());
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
      <h1>I.A</h1>
      <button type="button" onClick={connect}>Conectar</button>
      <p>{status === "pong" ? "conectado" : status}</p>
      <button type="button" onClick={() => setMode(mode === "glyph" ? "panel" : "glyph")}>
        {mode === "glyph" ? "Abrir painel" : "Recolher"}
      </button>

      {mode === "panel" && (
        <section className="chat">
          <div className="log">
            {lines.map((line) => (
              <p key={line.id} className={line.role}>{line.text}</p>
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
