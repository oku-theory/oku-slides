# Slide doctor plan (t-2186; spec 2026-12-13-slide-doctor-design.md)

1. **Hub budget** (`hub_turns.rs`, `hub.rs`): `reserve_doctor(turn) -> bool`, `DOCTOR_CALLS` = 2 per
   open turn; test in `hub_turns_tests.rs`: two granted, third refused, new turn resets, no turn refused.
2. **Reply and tool** (`doctor_tools.rs`, `doctor_rubric.md`, `tools.rs`, `handler.rs`, `tool_error.rs`):
   `slide_doctor`, images then JSON, `DoctorLimit` error with Fluent key `agent-error-doctor-limit`
   in the 20 locales; tests: reply shape, slide cap, budget refusal, localized error.
3. **Instructions** (`design.md`, `agent.md`) and the tool listing/budget tests; docs
   (`ARCHITECTURE.md`, `docs/usage.md` if the tool list is documented).
4. **Measure** with `oku-slides replay` and `just replay-smoke`; record in the task result.
