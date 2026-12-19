//! Deterministic Machine State and Fuel-Metered Evaluator.
//! Exact mirror of `DiscreteMath.SY.Semantics.State` and `DiscreteMath.SY.Semantics.eval`.

use crate::pipeline::{Op, PipelineStage};

/// Deterministic Machine State.
/// Minimal #![no_std] representation tracking pipeline stage and step count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    pub stage: PipelineStage,
    pub steps: u64,
    pub draft_singletons: heapless::Vec<crate::atom::Letter, 22>,
    pub finalized_gates: heapless::Vec<(crate::atom::Letter, crate::atom::Letter), 231>,
}

impl State {
    pub const fn initial() -> Self {
        Self {
            stage: PipelineStage::Chaqaq,
            steps: 0,
            draft_singletons: heapless::Vec::new(),
            finalized_gates: heapless::Vec::new(),
        }
    }

    pub const fn from_stage(stage: PipelineStage) -> Self {
        Self {
            stage,
            steps: 0,
            draft_singletons: heapless::Vec::new(),
            finalized_gates: heapless::Vec::new(),
        }
    }

    /// Advance one stage within state.
    /// Exact mirror of Lean 4 `SY.Semantics.קדם_מצב`.
    #[inline]
    pub const fn advance(self) -> Option<Self> {
        match self.stage.next() {
            Some(next_st) => Some(Self {
                stage: next_st,
                steps: self.steps.saturating_add(1),
            }),
            None => None,
        }
    }
}

/// Evaluator implementing the exact fuel law proved in `DiscreteMath.SY.Semantics`:
///
/// Fuel law invariants:
/// 1. `fuel == 0` -> `None` (Zero fuel cannot advance).
/// 2. `Op::Qadam` with `fuel >= 1`:
///    - If `rank < 5`: advances rank by 1 (`Some(State { stage: rank + 1, steps: steps + 1 })`).
///    - If `rank == 5` (Vatzar): returns `None` (no next stage).
/// 3. `Op::Rutz` with `fuel >= 1`:
///    - Recursive evaluation consuming 1 fuel per advance:
///      `match advance(s) { None => Some(s), Some(s') => eval(s', Rutz, fuel - 1) }`
///    - By theorem `רוץ_דלק_הכרחי` & `רוץ_דלק_מספיק`:
///      Reaches `Vatzar` (rank 5) if and only if `rank + fuel >= 6`.
///      If `rank + fuel < 6`, returns `None` (runs out of fuel before reaching end).
pub fn eval(mut s: State, op: Op, mut fuel: u64) -> Option<State> {
    if fuel == 0 {
        return None;
    }
    match op {
        Op::Qadam => s.advance(),
        Op::Rutz => {
            loop {
                match s.advance() {
                    None => return Some(s),
                    Some(s_next) => {
                        fuel = match fuel.checked_sub(1) {
                            Some(f) => f,
                            None => return None,
                        };
                        s = s_next;
                        if fuel == 0 {
                            return None;
                        }
                    }
                }
            }
        }
    }
}
