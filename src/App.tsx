import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  chatSendStream,
  conversationClear,
  conversationGet,
  filePick,
  fileRead,
  personaGet,
  personaSet,
  settingsGet,
  settingsSet,
  type Persona,
  type PickedFile,
  type ReadFile,
  type Settings,
} from "./lib/ipc";
import {
  bubbleTextFor,
  frameFile,
  frameForVariant,
  lastAssistantFor,
  mouthFile,
  mouthFor,
  pickDesktopPose,
  resolveAvatarState,
  type AvatarState,
  type DesktopPose,
  type IdleVariant,
} from "./lib/avatar";
import { resizeFor } from "./lib/window";

// --- v0 sprites (512×512, otimizados) ---
import poseIdle       from "./assets/nextrap/v0/pose_idle.png";
import poseAttentive  from "./assets/nextrap/v0/pose_attentive.png";
import poseFocused    from "./assets/nextrap/v0/pose_focused.png";
import poseSleep      from "./assets/nextrap/v0/pose_sleep.png";
import poseSmirk      from "./assets/nextrap/v0/pose_smirk.png";
import poseConcerned  from "./assets/nextrap/v0/pose_concerned.png";
import poseSurprised  from "./assets/nextrap/v0/pose_surprised.png";
// idle micro-animations
import idleBlinkHalf   from "./assets/nextrap/v0/idle-blink_half.png";
import idleBlinkClosed from "./assets/nextrap/v0/idle-blink_closed.png";
import idleLookLeft    from "./assets/nextrap/v0/idle-look_left.png";
import idleLookRight   from "./assets/nextrap/v0/idle-look_right.png";
import idleLookUp      from "./assets/nextrap/v0/idle-look_up.png";
import idleLookDown    from "./assets/nextrap/v0/idle-look_down.png";
// desktop poses
import poseSitFloor   from "./assets/nextrap/v0/pose_sit_floor.png";
import poseCrouch     from "./assets/nextrap/v0/pose_crouch.png";
import poseSitEdge    from "./assets/nextrap/v0/pose_sit_edge.png";
import poseDockLeft   from "./assets/nextrap/v0/pose_dock_left.png";
import poseDockRight  from "./assets/nextrap/v0/pose_dock_right.png";
import poseCeiling    from "./assets/nextrap/v0/pose_ceiling.png";
// mouth overlay (mantém 2048×2048 para alinhar com a pose)
import mouthClosed from "./assets/nextrap/v0/mouth-layer-0.png";
import mouthMid    from "./assets/nextrap/v0/mouth-layer-1.png";
import mouthOpen   from "./assets/nextrap/v0/mouth-layer-2.png";
import "./App.css";

type Mode = "glyph" | "panel";
type ChatLine = { id: number; role: "user" | "assistant"; text: string };

const STATUS_LABELS: Record<AvatarState, string> = {
  idle:      "PRESENTE",
  listening: "OUVINDO",
  speaking:  "FALANDO",
  thinking:  "PENSANDO",
  sleepy:    "DORMINDO",
  headpat:   "CARINHO",
  error:     "OFFLINE",
};

const ASSET_FILES: Record<string, string> = {
  "pose_idle.png":          poseIdle,
  "pose_attentive.png":     poseAttentive,
  "pose_focused.png":       poseFocused,
  "pose_sleep.png":         poseSleep,
  "pose_smirk.png":         poseSmirk,
  "pose_concerned.png":     poseConcerned,
  "pose_surprised.png":     poseSurprised,
  "idle-blink_half.png":    idleBlinkHalf,
  "idle-blink_closed.png":  idleBlinkClosed,
  "idle-look_left.png":     idleLookLeft,
  "idle-look_right.png":    idleLookRight,
  "idle-look_up.png":       idleLookUp,
  "idle-look_down.png":     idleLookDown,
  "pose_sit_floor.png":     poseSitFloor,
  "pose_crouch.png":        poseCrouch,
  "pose_sit_edge.png":      poseSitEdge,
  "pose_dock_left.png":     poseDockLeft,
  "pose_dock_right.png":    poseDockRight,
  "pose_ceiling.png":       poseCeiling,
  "mouth-layer-0.png":      mouthClosed,
  "mouth-layer-1.png":      mouthMid,
  "mouth-layer-2.png":      mouthOpen,
};

const LOOK_VARIANTS: IdleVariant[] = [
  "look_left", "look_right", "look_up", "look_down",
];

function App() {
  const [mode, setMode] = useState<Mode>("glyph");
  const [draft, setDraft] = useState("");
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [busy, setBusy] = useState(false);
  const [focused, setFocused] = useState(false);
  const [hovered, setHovered] = useState(false);
  const [failed, setFailed] = useState(false);
  const [sleepy, setSleepy] = useState(false);
  const [headpat, setHeadpat] = useState(false);
  const [glitchBurst, setGlitchBurst] = useState(false);
  const [poseShift, setPoseShift] = useState(false);
  const [showHistory, setShowHistory] = useState(false);
  const [ready, setReady] = useState(false);
  const [clearError, setClearError] = useState("");
  const [editPersona, setEditPersona] = useState(false);
  const [personaDraft, setPersonaDraft] = useState<Persona | null>(null);
  const [personaError, setPersonaError] = useState("");
  const [pendingFile, setPendingFile] = useState<PickedFile | null>(null);
  const [attachedFile, setAttachedFile] = useState<ReadFile | null>(null);
  const [attachError, setAttachError] = useState("");
  const [tokens, setTokens] = useState(0);
  const [persona, setPersona] = useState<Persona | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [modelDraft, setModelDraft] = useState("");
  const [idleVariant, setIdleVariant] = useState<IdleVariant>("base");
  const [desktopPose, setDesktopPose] = useState<DesktopPose>("none");
  const [mouthStep, setMouthStep] = useState(0); // 0 = closed, 1 = mid, 2 = open, cicla a 180ms

  const nextId       = useRef(0);
  const logEndRef    = useRef<HTMLDivElement>(null);
  const sleepyTimer  = useRef<number | undefined>(undefined);
  const headpatTimer = useRef<number | undefined>(undefined);
  const lastFrameKey = useRef<string | undefined>(undefined);

  // ── wake / sleepy ────────────────────────────────────────────────────────
  function wakeUp() {
    setSleepy(false);
    setDesktopPose("none");
    window.clearTimeout(sleepyTimer.current);
    sleepyTimer.current = window.setTimeout(() => setSleepy(true), 60_000);
  }

  function triggerHeadpat() {
    wakeUp();
    setHeadpat(true);
    window.clearTimeout(headpatTimer.current);
    headpatTimer.current = window.setTimeout(() => setHeadpat(false), 2_200);
  }

  // ── startup ──────────────────────────────────────────────────────────────
  useEffect(() => {
    void (async () => {
      let stored: Awaited<ReturnType<typeof conversationGet>> = [];
      try {
        stored = await conversationGet();
      } catch {
        // Banco sem histórico ainda é uma primeira execução válida.
      }
      if (stored.length) {
        const restored = stored.map((line) => ({
          id: nextId.current++,
          role: (line.role === "user" ? "user" : "assistant") as ChatLine["role"],
          text: line.text,
        }));
        setLines((prev) => [...restored, ...prev]);
      }

      try {
        const loaded = await personaGet();
        setPersona(loaded);
        setPersonaDraft(loaded);
        if (!stored.length) {
          setLines((prev) =>
            prev.length
              ? prev
              : [{ id: nextId.current++, role: "assistant", text: loaded.greeting }],
          );
        }
      } catch (error: unknown) {
        setFailed(true);
        setLines((prev) => [...prev, {
          id: nextId.current++,
          role: "assistant",
          text: `erro ao ler persona: ${String(error)}`,
        }]);
      } finally {
        setReady(true);
      }
    })();

    settingsGet()
      .then((loaded) => { setSettings(loaded); setModelDraft(loaded.model); })
      .catch(() => {});

    let unlisten: (() => void) | undefined;
    void listen<boolean>("ia://hover", (e) => setHovered(Boolean(e.payload)))
      .then((fn) => { unlisten = fn; })
      .catch(() => {});

    return () => {
      unlisten?.();
      window.clearTimeout(sleepyTimer.current);
      window.clearTimeout(headpatTimer.current);
    };
  }, []);

  // ── wake on activity ─────────────────────────────────────────────────────
  useEffect(() => { wakeUp(); }, [busy, focused, hovered, showHistory, draft]);

  // ── glitch burst ─────────────────────────────────────────────────────────
  useEffect(() => {
    let burstTimer: number | undefined;
    let nextTimer: number | undefined;
    const schedule = () => {
      nextTimer = window.setTimeout(() => {
        setGlitchBurst(true);
        burstTimer = window.setTimeout(() => setGlitchBurst(false), 220);
        schedule();
      }, 10_000 + Math.random() * 12_000);
    };
    schedule();
    return () => { window.clearTimeout(burstTimer); window.clearTimeout(nextTimer); };
  }, []);

  // ── ciclo da boca (ritmo fixo, independente da velocidade do stream) ─────
  // Troca de frame a cada 180 ms quando speaking, para de animar em outros estados.
  // Usa busy+tokens para derivar speaking sem depender de `state` (declarado depois).
  const isSpeaking = busy && tokens > 0;
  useEffect(() => {
    if (!isSpeaking) { setMouthStep(0); return; }
    const id = window.setInterval(() => {
      setMouthStep((s) => (s + 1) % 3);
    }, 180);
    return () => window.clearInterval(id);
  }, [isSpeaking]);

  // ── piscada procedural ───────────────────────────────────────────────────
  useEffect(() => {
    let t1: number, t2: number, t3: number, next: number;
    const scheduleBlink = () => {
      next = window.setTimeout(() => {
        setIdleVariant("blink_half");
        t1 = window.setTimeout(() => {
          setIdleVariant("blink_closed");
          t2 = window.setTimeout(() => {
            setIdleVariant("blink_half");
            t3 = window.setTimeout(() => { setIdleVariant("base"); scheduleBlink(); }, 60);
          }, 80);
        }, 60);
      }, 3_000 + Math.random() * 4_000);
    };
    scheduleBlink();
    return () => { [t1!, t2!, t3!, next!].forEach(window.clearTimeout); };
  }, []);

  // ── olhar aleatório ──────────────────────────────────────────────────────
  useEffect(() => {
    let restoreTimer: number, nextTimer: number;
    const scheduleLook = () => {
      nextTimer = window.setTimeout(() => {
        setIdleVariant(LOOK_VARIANTS[Math.floor(Math.random() * LOOK_VARIANTS.length)]);
        restoreTimer = window.setTimeout(() => { setIdleVariant("base"); scheduleLook(); }, 1_200);
      }, 8_000 + Math.random() * 12_000);
    };
    scheduleLook();
    return () => { window.clearTimeout(restoreTimer!); window.clearTimeout(nextTimer!); };
  }, []);

  // ── poses de desktop ─────────────────────────────────────────────────────
  // Quando o Nextrap está sleepy e o HUD não está visível, troca para uma
  // pose de desktop a cada 25–45 s.
  useEffect(() => {
    if (!sleepy) { setDesktopPose("none"); return; }
    let nextTimer: number;
    const schedulePose = () => {
      nextTimer = window.setTimeout(() => {
        setDesktopPose(pickDesktopPose());
        schedulePose();
      }, 25_000 + Math.random() * 20_000);
    };
    schedulePose();
    return () => window.clearTimeout(nextTimer);
  }, [sleepy]);

  // ── auto-scroll do histórico ──────────────────────────────────────────────
  useEffect(() => {
    if (showHistory) {
      logEndRef.current?.scrollIntoView({ behavior: "smooth" });
    }
  }, [lines, showHistory]);

  // ── persistir modelo ─────────────────────────────────────────────────────
  function saveModel() {
    const model = modelDraft.trim();
    if (!settings || !model || model === settings.model) return;
    const next = { ...settings, model };
    void settingsSet(next).then(() => setSettings(next)).catch(() => {});
  }

  function savePersona() {
    if (!personaDraft) return;
    if (!personaDraft.name.trim()) {
      setPersonaError("O nome não pode ficar vazio.");
      return;
    }
    void personaSet(personaDraft)
      .then(() => {
        setPersona(personaDraft);
        setPersonaError("");
        setEditPersona(false);
      })
      .catch((error: unknown) => setPersonaError(String(error)));
  }

  function clearConversation() {
    void conversationClear()
      .then(() => {
        setLines([]);
        setFailed(false);
        setClearError("");
      })
      .catch((error: unknown) => setClearError(String(error)));
  }

  function toggleMode() {
    const next: Mode = mode === "glyph" ? "panel" : "glyph";
    setMode(next);
    void resizeFor(next);
  }

  // ── anexar arquivo ───────────────────────────────────────────────────────
  async function pickFile() {
    setAttachError("");
    try {
      const picked = await filePick();
      if (picked) setPendingFile(picked);
    } catch (error: unknown) {
      setAttachError(String(error));
    }
  }

  async function confirmFile() {
    if (!pendingFile) return;
    try {
      const read = await fileRead(pendingFile.path);
      setAttachedFile(read);
      setPendingFile(null);
    } catch (error: unknown) {
      setAttachError(String(error));
      setPendingFile(null);
    }
  }

  // ── enviar mensagem ──────────────────────────────────────────────────────
  async function send() {
    const text = draft.trim();
    const content = attachedFile
      ? `${text}\n[arquivo: ${attachedFile.name}]\n${attachedFile.content}`.trim()
      : text;
    if (!content || busy) return;
    setAttachedFile(null);
    setDraft("");
    setBusy(true);
    setFailed(false);
    // Nunca abre o histórico automaticamente — o personagem deve permanecer visível.
    // O usuário vê a resposta na bolha de fala. Histórico é opt-in via botão "conversa".
    setTokens(0);
    const userId  = nextId.current++;
    const replyId = nextId.current++;
    setLines((prev) => [
      ...prev,
      { id: userId,  role: "user",      text: text || `[arquivo: ${attachedFile?.name}]` },
      { id: replyId, role: "assistant", text: "" },
    ]);
    try {
      await chatSendStream(content, (token) => {
        setTokens((n) => n + 1);
        setLines((prev) =>
          prev.map((l) => l.id === replyId ? { ...l, text: l.text + token } : l),
        );
      });
    } catch (error) {
      setFailed(true);
      setLines((prev) =>
        prev.map((l) =>
          l.id === replyId ? { ...l, text: `erro: ${String(error)}` } : l,
        ),
      );
    } finally {
      setBusy(false);
    }
  }

  // ── derivados ────────────────────────────────────────────────────────────
  const state = resolveAvatarState({ failed, headpat, busy, tokens, focused, sleepy });
  const frameKey = frameForVariant(state, idleVariant, desktopPose);
  const frame = ASSET_FILES[frameFile(frameKey) ?? ""] ?? poseIdle;
  const mouth = ASSET_FILES[mouthFile(mouthFor(mouthStep / 2)) ?? ""] ?? mouthClosed;
  const speech     = lastAssistantFor(lines);
  // Durante thinking: indicador animado. Durante speaking: texto completo com scroll.
  // Em idle/error: texto processado pelo bubbleTextFor (truncado/mapeado).
  const bubbleText = (state === "speaking")
    ? speech
    : bubbleTextFor(speech, state === "error");
  const msgCount   = lines.filter((l) => l.role === "user").length;
  const hudVisible =
    hovered || focused || busy || showHistory ||
    mode === "panel" || state === "error" || state === "headpat";

  // ── pose-shift flash ──────────────────────────────────────────────────────
  useEffect(() => {
    if (lastFrameKey.current && lastFrameKey.current !== frameKey) {
      setPoseShift(true);
      const t = window.setTimeout(() => setPoseShift(false), 210);
      lastFrameKey.current = frameKey;
      return () => window.clearTimeout(t);
    }
    lastFrameKey.current = frameKey;
  }, [frameKey]);

  useEffect(() => {
    void invoke("set_hud_active", { active: hudVisible }).catch(() => {});
  }, [hudVisible]);

  // ── input ────────────────────────────────────────────────────────────────
  const promptNode = (
    <div className="prompt">
      <button
        type="button"
        className="attach"
        onClick={() => void pickFile()}
        disabled={busy || !ready}
        aria-label="Anexar arquivo"
        title="Anexar arquivo"
      >
        +
      </button>
      <span className="sigil" aria-hidden="true">›</span>
      <input
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        onFocus={() => setFocused(true)}
        onBlur={() => setFocused(false)}
        onKeyDown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); void send(); } }}
        disabled={busy || !ready}
        placeholder="fale com o Nextrap…"
        aria-label="Mensagem"
        autoComplete="off"
        spellCheck={false}
      />
      {busy
        ? <span className="typing-dots" aria-hidden="true"><span/><span/><span/></span>
        : <span className={`caret ${state}`} aria-hidden="true" />
      }
      <button
        type="button"
        className="send"
        onClick={() => void send()}
        disabled={busy || !ready || (!draft.trim() && !attachedFile)}
        aria-label="Enviar"
      >
        ↑
      </button>
    </div>
  );

  // ── render ───────────────────────────────────────────────────────────────
  return (
    <main
      className={`container ${mode} ${hudVisible ? "hud-visible" : "hud-hidden"}`}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
    >
      {/* sprite */}
      <div
        className={`nextrap${glitchBurst ? " glitch-burst" : ""}${poseShift ? " pose-shift" : ""}`}
        data-state={state}
        aria-hidden="true"
      >
        <img className="pose" src={frame} alt="" />
        {state === "speaking" && <img className="mouth" src={mouth} alt="" />}
      </div>

      {/* zona de carinho — fica no topo do sprite */}
      {!showHistory && (
        <button
          type="button"
          className="pat-zone"
          onClick={triggerHeadpat}
          aria-label="Fazer carinho no Nextrap"
        />
      )}

      {/* barra de topo */}
      <header className="brand" data-tauri-drag-region>
        <span className="name" data-tauri-drag-region>
          {persona?.name ?? "I.A"}
        </span>
        <span className={`status ${state}`} data-tauri-drag-region>
          {STATUS_LABELS[state]}
        </span>
        <button
          type="button"
          className="ghost compact"
          onClick={() => setShowHistory((v) => !v)}
          aria-label={showHistory ? "Fechar conversa" : "Ver conversa"}
        >
          {showHistory ? "fechar" : (
            <>conversa{msgCount > 0 && <span className="msg-badge">{msgCount}</span>}</>
          )}
        </button>
      </header>

      {/* painel de chat */}
      {showHistory && (
        <section className="history" aria-label="histórico da conversa">
          {/* cabeçalho do chat */}
          <div className="chat-header">
            <span className="chat-title">conversa</span>
            <button
              type="button"
              className="ghost compact"
              onClick={clearConversation}
              disabled={busy || !ready}
              aria-label="Limpar conversa"
            >
              limpar
            </button>
            {clearError && <span className="clear-error">{clearError}</span>}
            <button
              type="button"
              className="ghost compact"
              disabled={!persona}
              onClick={() => {
                setPersonaDraft(persona);
                setPersonaError("");
                setEditPersona((open) => !open);
              }}
              aria-label="Editar persona"
            >
              {editPersona ? "fechar persona" : "persona"}
            </button>
            {mode === "panel" && (
              <label className="model-label" title="Reinicie para aplicar">
                <span>modelo</span>
                <input
                  className="model-input"
                  value={modelDraft}
                  onChange={(e) => setModelDraft(e.target.value)}
                  onBlur={saveModel}
                  onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
                  placeholder="ex: qwen2.5:0.5b"
                />
              </label>
            )}
          </div>

          {editPersona && personaDraft && (
            <form
              className="persona-form"
              onSubmit={(e) => { e.preventDefault(); savePersona(); }}
            >
              <label>nome <input value={personaDraft.name} onChange={(e) => setPersonaDraft({ ...personaDraft, name: e.target.value })} /></label>
              <label>saudação <input value={personaDraft.greeting} onChange={(e) => setPersonaDraft({ ...personaDraft, greeting: e.target.value })} /></label>
              <label>tom <input value={personaDraft.tone} onChange={(e) => setPersonaDraft({ ...personaDraft, tone: e.target.value })} /></label>
              <label>instruções <textarea rows={3} value={personaDraft.instructions} onChange={(e) => setPersonaDraft({ ...personaDraft, instructions: e.target.value })} /></label>
              {personaError && <span className="clear-error" role="alert">{personaError}</span>}
              <button type="submit" className="ghost compact">salvar persona</button>
            </form>
          )}

          {/* mensagens */}
          <div className="log" role="log" aria-live="polite">
            {lines.map((line) => (
              <div key={line.id} className={`msg msg-${line.role}`}>
                <span className="msg-role">
                  {line.role === "user" ? "você" : (persona?.name ?? "I.A")}
                </span>
                <p className="msg-text">
                  {line.text || (line.role === "assistant" && busy
                    ? <span className="typing-dots inline"><span/><span/><span/></span>
                    : null
                  )}
                </p>
              </div>
            ))}
            <div ref={logEndRef} />
          </div>
        </section>
      )}

      {/* bolha de fala (quando histórico fechado) */}
      {!showHistory && (
        <section
          className={`bubble ${state}`}
          data-state={state}
          title={state === "error" ? speech : undefined}
          aria-label="fala do Nextrap"
          aria-live="polite"
        >
          {state === "thinking"
            ? <span className="thinking-dots" aria-hidden="true"><span/><span/><span/></span>
            : bubbleText
          }
        </section>
      )}

      {promptNode}

      {pendingFile && (
        <div className="confirm-dialog" role="dialog" aria-label="Confirmar leitura de arquivo">
          <p>Ler este arquivo?</p>
          <code>{pendingFile.path}</code>
          <div className="confirm-actions">
            <button type="button" className="ghost compact" onClick={() => setPendingFile(null)}>cancelar</button>
            <button type="button" className="ghost compact" onClick={() => void confirmFile()}>ler</button>
          </div>
        </div>
      )}
      {attachedFile && (
        <div className="attached-chip" aria-label="Arquivo anexado">
          <span>📎 {attachedFile.name}</span>
          <button type="button" onClick={() => setAttachedFile(null)} aria-label="Remover anexo">×</button>
        </div>
      )}
      {attachError && <div className="attach-error" role="alert">{attachError}</div>}

      <div className="controls">
        <button type="button" className="ghost" onClick={toggleMode}>
          {mode === "glyph" ? "painel" : "recolher"}
        </button>
      </div>
    </main>
  );
}

export default App;
