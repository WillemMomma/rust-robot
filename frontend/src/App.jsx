import { useEffect, useState } from 'react'

// Must match the address your Rust backend binds to.
const WS_URL = 'ws://127.0.0.1:8080'

export default function App() {
  const [state, setState] = useState({ position: 0, velocity: 0, torque: 0 })
  const [connected, setConnected] = useState(false)

  // Open the WebSocket once on mount; auto-reconnect if the backend isn't up yet.
  useEffect(() => {
    let ws
    let reconnectTimer
    let closed = false

    const connect = () => {
      ws = new WebSocket(WS_URL)
      ws.onopen = () => setConnected(true)
      ws.onclose = () => {
        setConnected(false)
        if (!closed) reconnectTimer = setTimeout(connect, 1000)
      }
      ws.onerror = () => ws.close()
      ws.onmessage = (ev) => {
        try {
          setState(JSON.parse(ev.data))
        } catch {
          /* ignore malformed frames */
        }
      }
    }

    connect()
    return () => {
      closed = true
      clearTimeout(reconnectTimer)
      if (ws) ws.close()
    }
  }, [])

  // --- geometry ---
  const size = 420
  const cx = size / 2
  const cy = size / 2
  const len = 150 // visual link length, in pixels

  const theta = state.position ?? 0
  const target = state.target // optional — only drawn if the backend sends it

  // Angle convention: 0 rad = straight down, +angle swings toward the right.
  // (Tweak the trig here if your physics uses a different zero.)
  const tip = (angle) => ({
    x: cx + len * Math.sin(angle),
    y: cy + len * Math.cos(angle),
  })

  const tp = tip(theta)
  const tg = target != null ? tip(target) : null
  const deg = (r) => ((r * 180) / Math.PI).toFixed(1)

  return (
    <div
      style={{
        fontFamily: 'system-ui, sans-serif',
        padding: 24,
        color: '#e6e6e6',
        background: '#111',
        minHeight: '100vh',
      }}
    >
      <h1 style={{ fontSize: 20, margin: '0 0 4px' }}>1-DOF Arm</h1>
      <div style={{ fontSize: 13, marginBottom: 16, color: connected ? '#5fd35f' : '#d35f5f' }}>
        {connected ? '● connected' : '○ disconnected — is the Rust backend running?'}
      </div>

      <svg width={size} height={size} style={{ background: '#1a1a1a', borderRadius: 8 }}>
        {/* faint axes through the pivot */}
        <line x1={cx} y1={20} x2={cx} y2={size - 20} stroke="#2a2a2a" />
        <line x1={20} y1={cy} x2={size - 20} y2={cy} stroke="#2a2a2a" />

        {/* target ghost arm (dashed) */}
        {tg && <line x1={cx} y1={cy} x2={tg.x} y2={tg.y} stroke="#3a6ea5" strokeWidth={4} strokeDasharray="6 6" />}

        {/* the link */}
        <line x1={cx} y1={cy} x2={tp.x} y2={tp.y} stroke="#e6a33a" strokeWidth={8} strokeLinecap="round" />
        {/* end mass */}
        <circle cx={tp.x} cy={tp.y} r={12} fill="#e6a33a" />
        {/* pivot */}
        <circle cx={cx} cy={cy} r={8} fill="#888" />
      </svg>

      <div style={{ marginTop: 16, fontFamily: 'ui-monospace, monospace', fontSize: 14, lineHeight: 1.6 }}>
        <div>position: {theta.toFixed(4)} rad ({deg(theta)}°)</div>
        {target != null && <div>target:   {Number(target).toFixed(4)} rad ({deg(target)}°)</div>}
        <div>velocity: {(state.velocity ?? 0).toFixed(4)} rad/s</div>
        <div>torque:   {(state.torque ?? 0).toFixed(4)} N·m</div>
      </div>
    </div>
  )
}
