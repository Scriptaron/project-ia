import { useState } from "react";
import { ping } from "./lib/ipc";
import "./App.css";

type Mode = "glyph" | "panel";

function App() {
  const [status, setStatus] = useState("");
  const [mode, setMode] = useState<Mode>("glyph");

  async function connect() {
    setStatus(await ping());
  }

  return (
    <main className={`container ${mode}`}>
      <h1>I.A</h1>
      <button type="button" onClick={connect}>Conectar</button>
      <p>{status === "pong" ? "conectado" : status}</p>
      <button type="button" onClick={() => setMode(mode === "glyph" ? "panel" : "glyph")}>
        {mode === "glyph" ? "Abrir painel" : "Recolher"}
      </button>
    </main>
  );
}

export default App;