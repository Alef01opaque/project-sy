//! 6-Stage Pipeline and Abstract Operational Transitions.
//! Exact mirror of `DiscreteMath.SY.Operations.שלב_פעולה` and `DiscreteMath.SY.Semantics`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum PipelineStage {
    Chaqaq = 0, // חקק (rank 0)
    Chatzav = 1, // חצב (rank 1)
    Shaqal = 2,  // שקל (rank 2)
    Tzaraf = 3,  // צרף (rank 3)
    Hemir = 4,   // המיר (rank 4)
    Vatzar = 5,  // וצר (rank 5)
}

impl PipelineStage {
    pub const ALL: [PipelineStage; 6] = [
        PipelineStage::Chaqaq,
        PipelineStage::Chatzav,
        PipelineStage::Shaqal,
        PipelineStage::Tzaraf,
        PipelineStage::Hemir,
        PipelineStage::Vatzar,
    ];

    #[inline]
    pub const fn rank(self) -> u8 {
        self as u8
    }

    pub const fn from_rank(rank: u8) -> Option<Self> {
        match rank {
            0 => Some(PipelineStage::Chaqaq),
            1 => Some(PipelineStage::Chatzav),
            2 => Some(PipelineStage::Shaqal),
            3 => Some(PipelineStage::Tzaraf),
            4 => Some(PipelineStage::Hemir),
            5 => Some(PipelineStage::Vatzar),
            _ => None,
        }
    }

    /// Subsequent stage in the ordered pipeline; None for Vatzar.
    /// Exact mirror of Lean 4 `SY.Semantics.הבא`.
    #[inline]
    pub const fn next(self) -> Option<Self> {
        match self {
            PipelineStage::Chaqaq => Some(PipelineStage::Chatzav),
            PipelineStage::Chatzav => Some(PipelineStage::Shaqal),
            PipelineStage::Shaqal => Some(PipelineStage::Tzaraf),
            PipelineStage::Tzaraf => Some(PipelineStage::Hemir),
            PipelineStage::Hemir => Some(PipelineStage::Vatzar),
            PipelineStage::Vatzar => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            PipelineStage::Chaqaq => "chaqaq",
            PipelineStage::Chatzav => "chatzav",
            PipelineStage::Shaqal => "shaqal",
            PipelineStage::Tzaraf => "tzaraf",
            PipelineStage::Hemir => "hemir",
            PipelineStage::Vatzar => "vatzar",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "chaqaq" => Some(PipelineStage::Chaqaq),
            "chatzav" => Some(PipelineStage::Chatzav),
            "shaqal" => Some(PipelineStage::Shaqal),
            "tzaraf" => Some(PipelineStage::Tzaraf),
            "hemir" => Some(PipelineStage::Hemir),
            "vatzar" => Some(PipelineStage::Vatzar),
            _ => None,
        }
    }
}

/// Abstract Language Operations.
/// Exact mirror of Lean 4 `SY.Semantics.Op`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Op {
    /// Advance one stage in pipeline (requires fuel >= 1).
    Qadam,
    /// Run towards Vatzar consuming fuel until saturation or exhaustion.
    Rutz,
    /// Engrave a singleton.
    Chaqaq(crate::atom::Letter),
    /// Combine two singletons into a gate.
    Tzaraf(crate::atom::Letter, crate::atom::Letter),
}

impl Op {
    pub fn from_str(s: &str) -> Option<Self> {
        if s == "qadam" { return Some(Op::Qadam); }
        if s == "rutz" { return Some(Op::Rutz); }
        if s.starts_with("chaqaq(") {
            let l = crate::atom::Letter::from_repr(s.bytes().nth(7)? - b'0')?;
            return Some(Op::Chaqaq(l));
        }
        if s.starts_with("tzaraf(") {
            let l1 = crate::atom::Letter::from_repr(s.bytes().nth(7)? - b'0')?;
            let l2 = crate::atom::Letter::from_repr(s.bytes().nth(9)? - b'0')?;
            return Some(Op::Tzaraf(l1, l2));
        }
        None
    }
}
