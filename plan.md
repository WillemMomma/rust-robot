# Atlas — a robot control system in Rust

A learning project: build a robot control system from the ground up in Rust. Start with a
simulated 1-DOF arm and grow toward higher-level, autonomous control. The simulation stands
in for a real arm; everything above it is built against the same interface, so a real arm can
drop in later.

## Vision

A robot arm exposes its state (and, later, a camera feed) and accepts target commands, running
its own low-level control internally. On top of that sits higher-level control: a trajectory
layer that turns a target into a motion, and eventually a perception/AI "brain" that looks at
the scene, picks a target, and plans the motion. A frontend visualizes state and lets a user
set targets.

```
            ┌─────────────── Higher-level control (the "brain") ───────────────┐
camera ──>  | perception / AI (CNN)  ->  target selection  ->  trajectory plan  |
state  ──>  |                                                                   |
            └───────────────────────────────┬───────────────────────────────────┘
                                             v  (target / trajectory)
                                        controller
                                             v  (commands)
                                          robot  ──> state, camera (sensors)
```

## Architecture (bottom-up)

1. **Robot** — real hardware or its simulation. Accepts target commands, exposes state (and
   sensors), runs its own low-level control. Treated as a black-box arm.
2. **Controller / trajectory** — turns a target into a sequence of intermediate commands the
   robot follows.
3. **Brain** — perception (camera → model), target selection, high-level planning.
4. **Frontend / visualizer** — reads and renders state; sends targets.

## Current state

- **Robot:** a 1-DOF arm simulated with its own dynamics (inertia + gravity) and a low-level
  PD controller with gravity compensation. Given a target angle it servos to it and holds.
  Interface: `command(target)` sets the target (joint range −175°…175°); `read_state()`
  returns position / velocity / torque.
- **Runtime:** the robot runs continuously on its own thread at 50 Hz.
- **State out:** each tick the robot publishes its state into shared memory; other threads read
  the latest value.
- **Targets in:** targets are sent to the robot over a command channel from outside the robot
  thread.
- A second thread (currently `main`) reads and prints the live state.

Files: `src/robot.rs` (robot, dynamics, low-level control), `src/main.rs` (threads + wiring),
`frontend/` (scaffolded, not yet wired up).

## Design model (the rules this project sticks to)

**Concurrency**
- The robot is owned by exactly one thread; nothing else touches it directly.
- **State flows out** via shared latest-value memory (`Arc<Mutex<RobotState>>`). Readers always
  get the most recent state; intermediate values may be skipped. Correct because consumers only
  want the current state.
- **Commands flow in** via a channel (`mpsc`). Every command is delivered, in order, none
  dropped. Correct because commands are discrete events.
- These are two separate paths: state = shared memory (latest only), commands = channel (queue).

**Locking**
- Keep the locked section minimal: lock, copy in or out, unlock. Never sleep, print, or compute
  while holding a lock — it starves other threads. A lock releases when its guard goes out of
  scope.

**Timing**
- Control rate = how often the robot loop ticks in real time, set by the loop's sleep
  (20 ms → 50 Hz).
- `dt` = the simulated time step used by the physics; smaller `dt` = finer, smoother motion.
- A reader should poll at least as fast as the control rate to observe every published state.

## Roadmap

**Done**
- [x] Simulated 1-DOF arm with low-level PD + gravity-compensation control; settles on target.
- [x] Robot runs continuously on its own thread at a fixed rate.
- [x] State published to readers; target settable via a command channel.

**Next — make it a complete, steerable service**
- [ ] **Clean shutdown** — a quit command stops the robot loop; the main thread joins it so
      nothing is terminated mid-write.
- [ ] **Command interface** — settle the command set (set-target, quit) as a single message
      type; the robot drains all pending commands each tick.
- [ ] **Server** — expose the robot over HTTP / WebSocket: read current state, post a new
      target. The robot stays on its own thread; the server runs alongside and communicates
      only through the shared state and the command channel. (Likely: axum + tokio + serde.)
- [ ] **Frontend** — show live state and provide an input to set a target. Start minimal (a
      number that moves) to prove the full path end-to-end before adding visualization.

**Later — higher-level control and autonomy**
- [ ] **Trajectory builder / sampler** — turn a target into a smooth sequence of setpoints.
- [ ] **Higher-level controller** that follows a trajectory.
- [ ] **Perception + AI** — camera feed → target selection.
- [ ] **Visualizer** — render the arm's motion.
