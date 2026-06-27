# Atlas in Rust

A robot control system, built in Rust as a learning project. Start tiny, grow into
higher-level autonomous control.

## Long-term vision

A real robot arm exposes sensors (joint state, camera feed) and accepts commands.
On top of that we build a higher-level brain: perception + AI (e.g. a CNN) scans the
environment from the camera feed, picks a target point, and the system plans and moves
the arm to that target. It also has a higher level controller/planner that can interact and adjust to the environment. 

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

## Architecture layers (bottom-up)

1. **Robot** — the hardware (or its mock). Accepts commands, exposes state + sensors,
   and runs its own low-level control internally. We treat it as a black box arm.
2. **Controller / trajectory** — turns a target into a sequence of commands the robot
   follows.
3. **Brain** — perception (camera -> CNN), target selection, high-level planning.
4. **Visualizer** — independent process that samples and renders robot state.

## Build order (small steps)
Starting now we just want to create a simulated simple robot. As if you'd send a command to a robot arm, go to this joint config, and then the robot handles the rest. 
Attached to the joint is an arm of length l with a mass m. 
- [ ] **Mock robot** (current): a 1-DOF arm with its own dynamics + built-in low-level
      control. Command a target; it servos toward it over time. Endpoints:
      - `command(target)` — send a target joint position between -175 and 175 deg (or in rad). 
      - `read_state()` — read current joint state (position, velocity, ...)

- [ ] Trajectory builder / sampler
- [ ] Higher-level controller that follows a trajectory
- [ ] Perception + AI: camera feed -> target point
- [ ] Visualizer

Mock robot now stands in for the real arm; everything above is built against the same
interface so the real arm can drop in later.
